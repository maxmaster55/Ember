# Ember

A small tree-walking interpreted programming language written in Rust with a hand-written lexer, Pratt parser, and interactive REPL.

## Features

- **Lexer** with line and column tracking and UTF-8-safe scanning
- **Pratt parser** supporting operator precedence, grouping, and location-aware syntax errors
- **Tree-walking evaluator** with lexical environments, `let` bindings, `if`/`else` expressions, unary/binary operators, and recursive `fun` functions with `ret`
- **Runtime error handling** for division by zero, integer overflow, type mismatches, undefined identifiers, and recursion depth limits
- **Script runner & REPL** powered by `reedline`

## Example

`examples/factorial.ember`:

```ember
fun fact(n) {
    if n < 2 {
        ret 1;
    }
    ret n * fact(n - 1);
}

fact(5);
fact(10);
```

Run it:

```bash
cargo run --quiet -- examples/factorial.ember
```

Output:

```text
120
3628800
```

## Usage

Start the interactive REPL:

```bash
cargo run
```

Run a `.ember` file:

```bash
cargo run -- examples/fibonacci.ember
```

Build, lint, and test:

```bash
cargo build
cargo clippy --all-targets -- -D warnings
cargo test
```

## Project Structure

```text
src/
  token.rs      # Token types, keywords, and source positions
  lexer.rs      # Character scanner with line/column tracking
  ast.rs        # Abstract syntax tree nodes
  parser.rs     # Recursive-descent Pratt parser
  object.rs     # Runtime values and lexical environments
  evaluator.rs  # Tree-walking evaluator
  repl.rs       # File runner and interactive REPL
  lib.rs        # Library exports
  main.rs       # CLI entry point
examples/       # Sample .ember programs
tests/          # Integration tests
```

## Roadmap

- String literals and string operations
- Lists/arrays and indexing
- `while` loops and assignment/reassignment
- Built-in functions (e.g. `print`, `len`)
- Line comments (`//`)

## License

MIT — see [LICENSE](LICENSE).
