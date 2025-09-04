# 🦀 Rust Calculator

A simple command-line calculator built in Rust to demonstrate core Rust concepts including ownership, pattern matching, and error handling.

## 🚀 Quick Start

### Prerequisites
- Rust installed on your system
- Basic familiarity with command line

### Installation & Setup

1. **Clone or navigate to the project directory**
   ```bash
   cd rust_calculator
   ```

2. **Build the project**
   ```bash
   cargo build
   ```

3. **Run the calculator**
   ```bash
   cargo run
   ```

4. **Run tests**
   ```bash
   cargo test
   ```

## 🎯 How to Use

1. Run the program with `cargo run`
2. Enter a calculation in the format: `number operator number`
3. Supported operators: `+`, `-`, `*`, `/`
4. Example inputs:
   - `5 + 3`
   - `10 - 4`
   - `6 * 7`
   - `15 / 3`

## 🧠 Key Rust Concepts Demonstrated

### 1. **Ownership System**
```rust
let mut input = String::new(); // input owns the String
io::stdin().read_line(&mut input); // borrows input mutably
```

### 2. **Pattern Matching**
```rust
match operator {
    "+" => a + b,
    "-" => a - b,
    "*" => a * b,
    "/" => if b != 0.0 { a / b } else { 0.0 },
    _ => 0.0, // default case
}
```

### 3. **Error Handling**
```rust
io::stdin()
    .read_line(&mut input)
    .expect("Failed to read input"); // handles potential errors
```

### 4. **Type Safety**
```rust
let a: f64 = parts[0].parse().unwrap_or(0.0); // explicit type annotation
```

## 🧪 Testing

The project includes comprehensive tests covering:
- Basic arithmetic operations
- Division by zero handling
- Invalid input handling

Run tests with:
```bash
cargo test
```

## 📁 Project Structure

```
rust_calculator/
├── src/
│   └── main.rs          # Main application code
├── Cargo.toml           # Project configuration
└── README.md            # This file
```

## 🔧 Development Commands

```bash
cargo build              # Build the project
cargo run                # Run the project
cargo test               # Run tests
cargo check              # Check for compilation errors
cargo fmt                # Format code
cargo clippy             # Run linter
```

## 🎓 Learning Objectives

This project helps you understand:
- Basic Rust syntax and structure
- Ownership and borrowing concepts
- Pattern matching with `match` statements
- Error handling with `expect()`
- Unit testing in Rust
- Working with strings and parsing
- Command-line input/output

## 🚀 Next Steps

Try extending the calculator with:
- More mathematical operations (power, square root, etc.)
- Support for decimal numbers
- Better error messages
- Continuous calculation mode
- History of calculations

## 📚 Resources

- [Rust Book](https://doc.rust-lang.org/book/)
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/)
- [Rust Playground](https://play.rust-lang.org/)

---

*This project was created as part of the Moringa AI Capstone Project to demonstrate learning Rust through generative AI assistance.* 