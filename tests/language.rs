use noa::lexer::{Lexer, Token};
use noa::parser::Parser;
use noa::semantic::SemanticAnalyzer;
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_TEMP_ID: AtomicU64 = AtomicU64::new(0);
struct TestProject(PathBuf);
impl TestProject {
    fn new() -> Self {
        let id = NEXT_TEMP_ID.fetch_add(1, Ordering::Relaxed);
        let path =
            std::env::temp_dir().join(format!("noa-language-test-{}-{id}", std::process::id()));
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }
    fn compile(&self, source: &str) -> Output {
        fs::write(self.0.join("main.noa"), source).unwrap();
        fs::write(
            self.0.join("noa.toml"),
            "[build]\ntarget_dir = \"build\"\noutput = \"build/program\"\nkeep_temps = true\n",
        )
        .unwrap();
        Command::new(env!("CARGO_BIN_EXE_noa"))
            .arg("build")
            .arg(self.0.join("main.noa"))
            .arg("--config")
            .arg(self.0.join("noa.toml"))
            .output()
            .unwrap()
    }
    fn write_file(&self, relative_path: &str, content: &str) {
        let path = self.0.join(relative_path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }
    fn binary(&self) -> PathBuf {
        self.0.join("build/program")
    }
}
impl Drop for TestProject {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn print_accepts_mixed_primitive_arguments() {
    let project = TestProject::new();
    let output = project.compile(
        r#"import Lib::print;
fn main() {
    var signed: i32 = 7;
    var unsigned: u32 = 8;
    var wide: u64 = 9;
    print("fixed", ":", "overload", "\n");
    print("value=", 42, ", signed=", signed, ", unsigned=", unsigned,
        ", wide=", wide, ", ratio=", 3.5, ", enabled=", true);
}"#,
    );
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let run = Command::new(project.binary()).output().unwrap();
    assert!(run.status.success());
    assert_eq!(
        String::from_utf8_lossy(&run.stdout),
        "fixed:overload\nvalue=42, signed=7, unsigned=8, wide=9, ratio=3.5, enabled=1"
    );
}

#[test]
fn sys_clear_emits_terminal_clear_sequence() {
    let project = TestProject::new();
    let output = project.compile(
        r#"import Lib::sys;
fn main() {
    clear();
}"#,
    );
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let run = Command::new(project.binary()).output().unwrap();
    assert!(run.status.success());
    assert_eq!(run.stdout, b"\x1b[2J\x1b[H");
}

fn analyze(source: &str) -> Result<(), String> {
    let mut parser = Parser::new(Lexer::new(source));
    let program = parser.parse_program()?;
    SemanticAnalyzer::new().analyze(&program)
}

#[test]
fn parser_rejects_malformed_function_syntax() {
    assert!(Parser::new(Lexer::new("fn main( {"))
        .parse_program()
        .is_err());
}
#[test]
fn semantic_analysis_accepts_typed_functions_and_calls() {
    assert!(analyze("fn square(value: i64) -> i64 { return value * value; } fn main() { var answer: i64 = square(4); }").is_ok());
}
#[test]
fn semantic_analysis_rejects_incompatible_types() {
    assert!(analyze("fn main() { var answer: i64 = \"not an integer\"; }").is_err());
}

#[test]
fn self_hosted_frontend_sources_parse_as_noa() {
    for (name, source) in [
        ("lexer", include_str!("../noa/src/lexer.noa")),
        ("parser", include_str!("../noa/src/parser.noa")),
        ("lexer dump", include_str!("../noa/src/lexer_dump.noa")),
    ] {
        let mut parser = Parser::new(Lexer::new(source));
        assert!(
            parser.parse_program().is_ok(),
            "self-hosted {name} source did not parse"
        );
    }
}

#[test]
fn local_noa_imports_resolve_relative_to_each_module() {
    let project = TestProject::new();
    project.write_file("src/lexer.noa", include_str!("../noa/src/lexer.noa"));
    project.write_file("src/parser.noa", include_str!("../noa/src/parser.noa"));
    let output = project.compile(
        "import src::parser; fn main() { var source: string = \"1 + 2 * 3\"; var tree: ParseTree = parser_parse_expression(source); }",
    );
    assert!(
        output.status.success(),
        "compiler stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn self_hosted_parser_stores_ast_nodes_by_index() {
    let project = TestProject::new();
    project.write_file("src/lexer.noa", include_str!("../noa/src/lexer.noa"));
    project.write_file("src/parser.noa", include_str!("../noa/src/parser.noa"));
    let output = project.compile(
        r#"import src::parser; import Lib::print; import Lib::list; import Lib::Str;
fn main() {
    var source: string = "1 + 2 * 3";
    var tree: ParseTree = parser_parse_expression(source);
    var root: string = get(tree.nodes, tree.root);
    print(root, "\n");
    print(Str(size(tree.nodes)), "\n");
    parser_destroy_nodes(tree.nodes);
}"#,
    );
    assert!(
        output.status.success(),
        "compiler stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let run = Command::new(project.binary()).output().unwrap();
    assert!(run.status.success());
    assert_eq!(String::from_utf8_lossy(&run.stdout), "5|0|3\n5\n");
}

fn rust_token_signature(token: Token) -> String {
    let (kind, payload) = match token {
        Token::Identifier(value) => ("Identifier", Some(value)),
        Token::Number(value) => ("Number", Some(value)),
        Token::StringLiteral(value) => ("StringLiteral", Some(value)),
        Token::FormatStringLiteral(value) => ("FormatStringLiteral", Some(value)),
        Token::Illegal(value) => ("Illegal", Some(value)),
        token => (token_kind_name(&token), None),
    };
    let payload = payload
        .map(|value| {
            value
                .as_bytes()
                .iter()
                .map(u8::to_string)
                .collect::<Vec<_>>()
                .join(",")
        })
        .unwrap_or_default();
    format!("{kind}|{payload}")
}

fn token_kind_name(token: &Token) -> &'static str {
    match token {
        Token::Fn => "Fn",
        Token::Var => "Var",
        Token::Const => "Const",
        Token::Struct => "Struct",
        Token::Enum => "Enum",
        Token::If => "If",
        Token::Elif => "Elif",
        Token::Else => "Else",
        Token::While => "While",
        Token::For => "For",
        Token::Match => "Match",
        Token::Return => "Return",
        Token::Break => "Break",
        Token::Continue => "Continue",
        Token::Req => "Req",
        Token::Post => "Post",
        Token::Res => "Res",
        Token::And => "And",
        Token::Or => "Or",
        Token::Not => "Not",
        Token::In => "In",
        Token::Int => "Int",
        Token::I64 => "I64",
        Token::U64 => "U64",
        Token::I32 => "I32",
        Token::U32 => "U32",
        Token::Float => "Float",
        Token::Bool => "Bool",
        Token::String => "String",
        Token::True => "True",
        Token::False => "False",
        Token::As => "As",
        Token::Import => "Import",
        Token::From => "From",
        Token::Extern => "Extern",
        Token::Pub => "Pub",
        Token::Mut => "Mut",
        Token::Own => "Own",
        Token::Borrow => "Borrow",
        Token::Bmut => "Bmut",
        Token::Any => "Any",
        Token::Assert => "Assert",
        Token::Panic => "Panic",
        Token::Plus => "Plus",
        Token::Minus => "Minus",
        Token::Star => "Star",
        Token::Slash => "Slash",
        Token::Percent => "Percent",
        Token::Equal => "Equal",
        Token::DoubleEqual => "DoubleEqual",
        Token::NotEqual => "NotEqual",
        Token::Less => "Less",
        Token::LessEqual => "LessEqual",
        Token::Greater => "Greater",
        Token::GreaterEqual => "GreaterEqual",
        Token::LParen => "LParen",
        Token::RParen => "RParen",
        Token::LBrace => "LBrace",
        Token::RBrace => "RBrace",
        Token::Colon => "Colon",
        Token::DoubleColon => "DoubleColon",
        Token::Comma => "Comma",
        Token::Semicolon => "Semicolon",
        Token::Arrow => "Arrow",
        Token::FatArrow => "FatArrow",
        Token::Dot => "Dot",
        Token::DotDot => "DotDot",
        Token::Ellipsis => "Ellipsis",
        Token::Eof => "Eof",
        Token::Identifier(_)
        | Token::Number(_)
        | Token::StringLiteral(_)
        | Token::FormatStringLiteral(_)
        | Token::Illegal(_) => unreachable!(),
    }
}

#[test]
fn self_hosted_lexer_matches_rust_on_frontend_sources() {
    let project = TestProject::new();
    project.write_file("src/lexer.noa", include_str!("../noa/src/lexer.noa"));
    project.write_file(
        "src/lexer_dump.noa",
        include_str!("../noa/src/lexer_dump.noa"),
    );
    let output = project.compile(
        r#"import src::lexer_dump; import Lib::io; import Lib::sys; import Lib::free;
fn main() {
    var path: string = arg(1);
    var source: string = read_text(path);
    free(path);
    lexer_dump(source);
    free(source);
}"#,
    );
    assert!(
        output.status.success(),
        "compiler stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    for (name, source) in [
        ("lexer.noa", include_str!("../noa/src/lexer.noa")),
        ("parser.noa", include_str!("../noa/src/parser.noa")),
    ] {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("noa/src")
            .join(name);
        let run = Command::new(project.binary()).arg(path).output().unwrap();
        assert!(
            run.status.success(),
            "self-hosted lexer failed on {name}: {}",
            String::from_utf8_lossy(&run.stderr)
        );
        let actual = String::from_utf8_lossy(&run.stdout)
            .lines()
            .map(str::to_string)
            .collect::<Vec<_>>();
        let mut rust_lexer = Lexer::new(source);
        let mut expected = Vec::new();
        loop {
            let token = rust_lexer.next_token();
            let is_eof = token == Token::Eof;
            expected.push(rust_token_signature(token));
            if is_eof {
                break;
            }
        }
        assert_eq!(actual, expected, "token stream differs for {name}");
    }

    for (name, source) in [
        ("invalid-escape", r#""a\q" tail"#),
        ("format-strings", r#"f"hello {name}" f"bad\q" "#),
        ("unicode", "ñ"),
        ("unclosed-string", r#""unfinished"#),
        ("unclosed-format-string", r#"f"unfinished"#),
    ] {
        let path = project.0.join(format!("{name}.noa"));
        fs::write(&path, source).unwrap();
        let run = Command::new(project.binary()).arg(&path).output().unwrap();
        assert!(
            run.status.success(),
            "self-hosted lexer failed on {name}: {}",
            String::from_utf8_lossy(&run.stderr)
        );
        let actual = String::from_utf8_lossy(&run.stdout)
            .lines()
            .map(str::to_string)
            .collect::<Vec<_>>();
        let mut rust_lexer = Lexer::new(source);
        let mut expected = Vec::new();
        loop {
            let token = rust_lexer.next_token();
            let is_eof = token == Token::Eof;
            expected.push(rust_token_signature(token));
            if is_eof {
                break;
            }
        }
        assert_eq!(actual, expected, "token stream differs for {name}");
    }
}

#[test]
fn self_hosted_parser_uses_token_kinds_and_handles_long_expressions() {
    let project = TestProject::new();
    project.write_file("src/lexer.noa", include_str!("../noa/src/lexer.noa"));
    project.write_file("src/parser.noa", include_str!("../noa/src/parser.noa"));
    let output = project.compile(
        r#"import src::parser; import Lib::io; import Lib::sys; import Lib::free;
fn main() {
    var path: string = arg(1);
    var mode: string = arg(2);
    var source: string = read_text(path);
    free(path);
    var tree: ParseTree = parser_parse_expression(source);
    if mode == "invalid" {
        if tree.error == "" { panic("parser accepted a quoted operator"); }
    } else {
        if tree.error != "" { panic(tree.error); }
        parser_destroy_nodes(tree.nodes);
    }
    free(mode);
    free(source);
}"#,
    );
    assert!(
        output.status.success(),
        "compiler stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let quoted_operator = project.0.join("quoted-operator.noa");
    fs::write(&quoted_operator, r#"1 "+" 2"#).unwrap();
    let run = Command::new(project.binary())
        .arg(&quoted_operator)
        .arg("invalid")
        .output()
        .unwrap();
    assert!(
        run.status.success(),
        "quoted operator should be rejected: {}",
        String::from_utf8_lossy(&run.stderr)
    );

    let long_expression = project.0.join("long-expression.noa");
    fs::write(&long_expression, vec!["1"; 64_000].join("+")).unwrap();
    let run = Command::new(project.binary())
        .arg(&long_expression)
        .arg("valid")
        .output()
        .unwrap();
    assert!(
        run.status.success(),
        "parser failed on long valid expression: {}",
        String::from_utf8_lossy(&run.stderr)
    );
}

#[test]
fn aggregate_string_payloads_transfer_ownership() {
    for source in [
        r#"import Lib::concat; import Lib::free;
struct Box { text: string }
fn main() {
    var text: string = concat("hello", " world");
    var value: Box = Box { text: text };
    free(text);
}"#,
        r#"import Lib::concat; import Lib::free;
enum Message { Text(string) }
fn main() {
    var text: string = concat("hello", " world");
    var value: Message = Message::Text(text);
    free(text);
}"#,
    ] {
        let project = TestProject::new();
        let output = project.compile(source);
        assert!(
            !output.status.success(),
            "aggregate string ownership violation compiled: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

#[test]
fn empty_main_compiles_and_runs() {
    let project = TestProject::new();
    let output = project.compile("fn main() {}");
    assert!(
        output.status.success(),
        "compiler stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        Command::new(project.binary()).status().unwrap().code(),
        Some(0)
    );
}
#[test]
fn lib_constructors_dispatch_and_run_nested_calls() {
    let project = TestProject::new();
    let source = r#"import Lib::print; import Lib::Str; import Lib::abs; import Lib::Int;
fn main() { print(Str(42)); print(" "); print(Str(abs(Int("-7")))); print("\n"); }"#;
    let output = project.compile(source);
    assert!(
        output.status.success(),
        "compiler stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let run = Command::new(project.binary()).output().unwrap();
    assert!(run.status.success());
    assert_eq!(String::from_utf8_lossy(&run.stdout), "42 7\n");
}

#[test]
fn str_formats_all_supported_integer_widths() {
    let project = TestProject::new();
    let source = r#"import Lib::print; import Lib::Str;
fn main() {
    var signed: i32 = -2147483648;
    var unsigned: u32 = 4294967295;
    var wide: u64 = 18446744073709551615;
    print(Str(signed)); print(" ");
    print(Str(unsigned)); print(" ");
    print(Str(wide)); print("\n");
}"#;
    let output = project.compile(source);
    assert!(
        output.status.success(),
        "compiler stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let run = Command::new(project.binary()).output().unwrap();
    assert!(run.status.success());
    assert_eq!(
        String::from_utf8_lossy(&run.stdout),
        "-2147483648 4294967295 18446744073709551615\n"
    );
}

#[test]
fn elif_and_numeric_for_ranges_compile_and_run() {
    let project = TestProject::new();
    let source = r#"import Lib::print; import Lib::Str;
fn main() {
    if false { var value: i64 = 1; print(Str(value)); }
    elif true { var value: i64 = 2; print(Str(value)); }
    else { var value: i64 = 3; print(Str(value)); }
    for index in 1..4 { print(Str(index)); }
    print("\n");
}"#;
    let output = project.compile(source);
    assert!(
        output.status.success(),
        "compiler stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let run = Command::new(project.binary()).output().unwrap();
    assert!(run.status.success());
    assert_eq!(String::from_utf8_lossy(&run.stdout), "2123\n");
}

#[test]
fn descending_while_is_accepted_by_the_termination_heuristic() {
    let project = TestProject::new();
    let source = r#"import Lib::print; import Lib::Str;
fn main() {
    var mut index: i64 = 3;
    while index > 0 {
        print(Str(index));
        index = index - 1;
    }
    print("\n");
}"#;
    let output = project.compile(source);
    assert!(
        output.status.success(),
        "compiler stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let run = Command::new(project.binary()).output().unwrap();
    assert!(run.status.success());
    assert_eq!(String::from_utf8_lossy(&run.stdout), "321\n");
}

#[test]
fn while_with_opposing_counter_updates_is_rejected() {
    let project = TestProject::new();
    let output =
        project.compile("fn main() { var mut i: i64 = 3; while i > 0 { i = i - 1; i = i + 1; } }");
    assert!(!output.status.success());

    let output = project.compile(
        "fn raise(bmut value: i64) { value = value + 1; } fn main() { var mut i: i64 = 3; while i > 0 { raise(i); i = i - 1; } }",
    );
    assert!(!output.status.success());
}

#[test]
fn while_termination_checks_break_nested_loops_and_self_bounds() {
    let project = TestProject::new();
    let break_before_update =
        project.compile("fn main() { var mut i: i64 = 1; while i > 0 { break; i = i - 1; } }");
    assert!(
        break_before_update.status.success(),
        "compiler stderr: {}",
        String::from_utf8_lossy(&break_before_update.stderr)
    );

    let nested_finite_loops = project.compile(
        "fn main() { var mut outer: i64 = 0; while outer < 2 { var mut inner: i64 = 0; while inner < 2 { inner = inner + 1; } outer = outer + 1; } }",
    );
    assert!(
        nested_finite_loops.status.success(),
        "compiler stderr: {}",
        String::from_utf8_lossy(&nested_finite_loops.stderr)
    );

    let self_bound =
        project.compile("fn main() { var mut i: i64 = 1; while i <= i { i = i + 1; } }");
    assert!(!self_bound.status.success());

    let inner_loop_in_for = project.compile(
        "fn main() { for index in 0..1 { var mut i: i64 = 1; while i > 0 { i = i + 1; } } }",
    );
    assert!(!inner_loop_in_for.status.success());
}

#[test]
fn structs_construct_access_and_cross_function_boundaries() {
    let project = TestProject::new();
    let source = r#"import Lib::print; import Lib::Str;
struct Point { x: i64, y: i64 }
fn sum(point: Point) -> i64 { return point.x + point.y; }
fn make_point() -> Point { return Point { x: 7, y: 5 }; }
fn main() {
    var mut point: Point = make_point();
    point.x = 9;
    print(Str(sum(point))); print("\n");
}"#;
    let output = project.compile(source);
    assert!(
        output.status.success(),
        "compiler stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let run = Command::new(project.binary()).output().unwrap();
    assert!(run.status.success());
    assert_eq!(String::from_utf8_lossy(&run.stdout), "14\n");
}

#[test]
fn integer_literals_use_the_assignment_and_struct_field_types() {
    let project = TestProject::new();
    let source = r#"import Lib::print; import Lib::Str;
struct Q { n: i32 }
fn main() {
    var mut x: i32 = 0;
    x = 5;
    var mut wide: u64 = 0;
    wide = 18446744073709551615;
    var q: Q = Q { n: 5 };
    print(Str(x)); print(" "); print(Str(wide)); print(" "); print(Str(q.n)); print("\n");
}"#;
    let output = project.compile(source);
    assert!(
        output.status.success(),
        "compiler stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let run = Command::new(project.binary()).output().unwrap();
    assert!(run.status.success());
    assert_eq!(
        String::from_utf8_lossy(&run.stdout),
        "5 18446744073709551615 5\n"
    );
}

#[test]
fn enum_string_payloads_compile_and_match() {
    let project = TestProject::new();
    let source = r#"import Lib::print;
enum Token { Identifier(string), Literal(string), End }
fn show(token: Token) {
    match token {
        Token::Identifier(text) => print(text),
        Token::Literal(text) => print(text),
        Token::End => print("end")
    }
}
fn main() {
    show(Token::Identifier("name"));
    print(" ");
    show(Token::Literal("\"text\""));
    print(" ");
    show(Token::End);
    print("\n");
}"#;
    let output = project.compile(source);
    assert!(
        output.status.success(),
        "compiler stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let run = Command::new(project.binary()).output().unwrap();
    assert!(run.status.success());
    assert_eq!(String::from_utf8_lossy(&run.stdout), "name \"text\" end\n");
}

#[test]
fn str_accepts_struct_field_access() {
    let project = TestProject::new();
    let source = r#"import Lib::print; import Lib::Str;
struct Point { x: i64 }
fn main() {
    var point: Point = Point { x: 42 };
    print(Str(point.x)); print("\n");
}"#;
    let output = project.compile(source);
    assert!(
        output.status.success(),
        "compiler stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let run = Command::new(project.binary()).output().unwrap();
    assert!(run.status.success());
    assert_eq!(String::from_utf8_lossy(&run.stdout), "42\n");
}

#[test]
fn nested_struct_fields_can_be_assigned() {
    let project = TestProject::new();
    let source = r#"import Lib::print; import Lib::Str;
struct Inner { value: i64 }
struct Outer { inner: Inner }
fn main() {
    var mut outer: Outer = Outer { inner: Inner { value: 3 } };
    outer.inner.value = 42;
    print(Str(outer.inner.value)); print("\n");
}"#;
    let output = project.compile(source);
    assert!(
        output.status.success(),
        "compiler stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let run = Command::new(project.binary()).output().unwrap();
    assert!(run.status.success());
    assert_eq!(String::from_utf8_lossy(&run.stdout), "42\n");
}

#[test]
fn enums_construct_match_and_extract_payloads() {
    let project = TestProject::new();
    let source = r#"import Lib::print; import Lib::Str;
enum Value { Number(i32), Count(i64), Rate(float), Enabled(bool), Empty }
fn make_number() -> Value { return Value::Number(-23); }
fn show(value: Value) {
    match value {
        Value::Number(number) => print(Str(number)),
        Value::Count(count) => print(Str(count)),
        Value::Rate(rate) => print(Str(rate)),
        Value::Enabled(enabled) => print(Str(enabled)),
        Value::Empty => print("empty")
    }
}
fn main() {
    show(make_number());
    print(" ");
    show(Value::Count(17));
    print(" ");
    show(Value::Rate(2.5));
    print(" ");
    show(Value::Enabled(true));
    print(" ");
    show(Value::Empty);
    print("\n");
}"#;
    let output = project.compile(source);
    assert!(
        output.status.success(),
        "compiler stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let run = Command::new(project.binary()).output().unwrap();
    assert!(run.status.success());
    assert_eq!(
        String::from_utf8_lossy(&run.stdout),
        "-23 17 2.5 true empty\n"
    );
}

#[test]
fn match_rejects_an_uncovered_enum_variant() {
    let result = analyze(
        r#"enum Choice { Left, Right }
fn main() {
    var choice: Choice = Choice::Left;
    match choice { Choice::Left => choice }
}"#,
    );
    assert!(result
        .unwrap_err()
        .contains("match no cubre todas las variantes"));
}
#[test]
fn no_lib_functions_are_injected_without_import() {
    let project = TestProject::new();
    let output = project.compile("fn main() { print(\"x\"); }");
    assert!(!output.status.success());
}
#[test]
fn print_accepts_two_strings() {
    let project = TestProject::new();
    let source = r#"import Lib::print; import Lib::zgx;
fn main() { print(zgx.last_error(), "\n"); }"#;
    let output = project.compile(source);
    assert!(
        output.status.success(),
        "compiler stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let run = Command::new(project.binary()).output().unwrap();
    assert!(run.status.success());
    assert_eq!(String::from_utf8_lossy(&run.stdout), "\n");
}

#[test]
fn own_parameter_accepts_a_single_transfer() {
    let project = TestProject::new();
    let source = r#"import Lib::print;
fn consume(own value: string) { print(value); }
fn main() { var value: string = "transferred"; consume(value); }"#;
    let output = project.compile(source);
    assert!(
        output.status.success(),
        "source: {source}\ncompiler stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let run = Command::new(project.binary()).output().unwrap();
    assert!(run.status.success());
    assert_eq!(String::from_utf8_lossy(&run.stdout), "transferred");
}

#[test]
fn own_parameter_rejects_reuse_after_transfer() {
    let project = TestProject::new();
    let output = project.compile(
        "fn consume(own value: string) {} fn main() { var value: string = \"x\"; consume(value); consume(value); }",
    );
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("ya fue movida/liberada"));
}

#[test]
fn logical_operators_short_circuit() {
    let project = TestProject::new();
    let source = r#"import Lib::print;
fn main() {
    var zero: i64 = 0;
    var and_result: bool = zero != 0 and 10 / zero > 1;
    var or_result: bool = zero == 0 or 10 / zero > 1;
    if and_result { print("and-bad"); } else { print("and-ok"); }
    if or_result { print(" or-ok"); } else { print(" or-bad"); }
}"#;
    let output = project.compile(source);
    assert!(
        output.status.success(),
        "compiler stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let run = Command::new(project.binary()).output().unwrap();
    assert!(
        run.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&run.stdout), "and-ok or-ok");
}

#[test]
fn negating_the_minimum_i64_reports_overflow() {
    let project = TestProject::new();
    let output = project.compile(
        "fn main() { var minimum: i64 = -9223372036854775808; var negated: i64 = -minimum; }",
    );
    assert!(
        output.status.success(),
        "compiler stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let run = Command::new(project.binary()).output().unwrap();
    assert!(!run.status.success());
    assert!(
        String::from_utf8_lossy(&run.stderr).contains("integer overflow"),
        "stderr: {}",
        String::from_utf8_lossy(&run.stderr)
    );
}

#[test]
fn panic_flushes_stdout_before_aborting() {
    let project = TestProject::new();
    let source = r#"import Lib::print;
fn main() {
    var zero: i64 = 0;
    print("before failure");
    var result: i64 = 1 / zero;
}"#;
    let output = project.compile(source);
    assert!(
        output.status.success(),
        "compiler stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let run = Command::new(project.binary()).output().unwrap();
    assert!(!run.status.success());
    assert_eq!(String::from_utf8_lossy(&run.stdout), "before failure");
    assert!(
        String::from_utf8_lossy(&run.stderr).contains("division by zero"),
        "stderr: {}",
        String::from_utf8_lossy(&run.stderr)
    );
}

#[test]
fn oversized_i64_literal_is_rejected_during_compilation() {
    let project = TestProject::new();
    let output = project.compile("fn main() { var value: i64 = 9223372036854775808; }");
    assert!(!output.status.success());
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("fuera del rango"),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn u64_max_literal_resolves_as_a_function_argument() {
    let project = TestProject::new();
    let source = r#"import Lib::print;
fn check_max(value: u64) {
    if value == 18446744073709551615 { print("u64-max"); }
}
fn main() { check_max(18446744073709551615); }"#;
    let output = project.compile(source);
    assert!(
        output.status.success(),
        "compiler stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let run = Command::new(project.binary()).output().unwrap();
    assert!(
        run.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&run.stdout), "u64-max");
}

#[test]
fn integer_guards_cover_i32_u32_overflow_and_division_edge_cases() {
    let cases = [
        (
            "fn main() { var x: i64 = 9223372036854775807; var one: i64 = 1; var y: i64 = x + one; }",
            "integer overflow",
        ),
        (
            "fn main() { var x: i32 = 2147483647; var one: i32 = 1; var y: i32 = x + one; }",
            "integer overflow",
        ),
        (
            "fn main() { var x: u32 = 4294967295; var one: u32 = 1; var y: u32 = x + one; }",
            "integer overflow",
        ),
        (
            "fn main() { var one: i32 = 1; var zero: i32 = 0; var x: i32 = one % zero; }",
            "division by zero",
        ),
        (
            "fn main() { var one: i32 = 1; var zero: i32 = 0; var x: i32 = one / zero; }",
            "division by zero",
        ),
        (
            "fn main() { var x: i32 = -2147483648; var minus_one: i32 = -1; var y: i32 = x / minus_one; }",
            "integer overflow",
        ),
        (
            "fn main() { var x: i64 = -9223372036854775808; var minus_one: i64 = -1; var y: i64 = x / minus_one; }",
            "integer overflow",
        ),
        (
            "fn require_positive(value: i64) -> i64\n    req value > 0;\n{ return value; }\nfn main() { var result: i64 = require_positive(0); }",
            "req failed",
        ),
    ];
    for (source, expected_message) in cases {
        let project = TestProject::new();
        let output = project.compile(source);
        assert!(
            output.status.success(),
            "source: {source}\ncompiler stderr: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let run = Command::new(project.binary()).output().unwrap();
        assert!(!run.status.success());
        assert!(
            String::from_utf8_lossy(&run.stderr).contains(expected_message),
            "expected {expected_message:?}; stderr: {}",
            String::from_utf8_lossy(&run.stderr)
        );
    }
}

#[test]
fn zgx_import_supports_qualified_calls_and_links_native_backend() {
    let project = TestProject::new();
    let source = "import Lib::zgx; import Lib::Str; fn main() { var version: string = Str(zgx.version()); if zgx.is_open(\"\") { return; } }";
    let output = project.compile(source);
    assert!(
        output.status.success(),
        "compiler stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        Command::new(project.binary()).status().unwrap().code(),
        Some(0)
    );
}

#[test]
fn nc_file_compiles_directly_to_binary_by_extension() {
    let project = TestProject::new();
    project.write_file(
        "suma.nc",
        "func main() -> i32\n  r0:i64 = const 20\n  r1:i64 = const 22\n  r2:i64 = Add r0, r1\n  r3:i32 = cast i64 r2\n  return r3\nend\n",
    );
    project.write_file(
        "noa.toml",
        "[build]\ntarget_dir = \"build\"\noutput = \"build/program\"\nkeep_temps = true\n",
    );
    let output = Command::new(env!("CARGO_BIN_EXE_noa"))
        .arg(project.0.join("suma.nc"))
        .arg("--config")
        .arg(project.0.join("noa.toml"))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "compiler stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let run = Command::new(project.binary()).output().unwrap();
    assert_eq!(run.status.code(), Some(42));
}

#[test]
fn nc_subcommand_ll_only_writes_llvm_without_binary() {
    let project = TestProject::new();
    project.write_file(
        "simple.nc",
        "func main() -> i32\n  r0:i32 = const 7\n  return r0\nend\n",
    );
    project.write_file(
        "noa.toml",
        "[build]\ntarget_dir = \"build\"\noutput = \"build/program\"\n",
    );
    let output = Command::new(env!("CARGO_BIN_EXE_noa"))
        .arg("nc")
        .arg(project.0.join("simple.nc"))
        .arg("--config")
        .arg(project.0.join("noa.toml"))
        .arg("--ll-only")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "compiler stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let ll = project.0.join("build/simple.ll");
    assert!(ll.exists(), "debe generarse el .ll en {}", ll.display());
    let text = fs::read_to_string(&ll).unwrap();
    assert!(text.contains("define i32 @main()"));
    assert!(!project.binary().exists(), "con --ll-only no debe haber binario");
}
