use std::io;

fn main() {
    println!("🦀 Welcome to Rust Calculator!");
    println!("Enter your calculation (e.g., 5 + 3):");
    
    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input");
    
    let result = calculate(&input);
    println!("Result: {}", result);
}

fn calculate(expression: &str) -> f64 {
    let parts: Vec<&str> = expression.trim().split_whitespace().collect();
    
    if parts.len() != 3 {
        return 0.0;
    }
    
    let a: f64 = parts[0].parse().unwrap_or(0.0);
    let operator = parts[1];
    let b: f64 = parts[2].parse().unwrap_or(0.0);
    
    match operator {
        "+" => a + b,
        "-" => a - b,
        "*" => a * b,
        "/" => if b != 0.0 { a / b } else { 0.0 },
        _ => 0.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_addition() {
        assert_eq!(calculate("5 + 3"), 8.0);
    }

    #[test]
    fn test_subtraction() {
        assert_eq!(calculate("10 - 4"), 6.0);
    }

    #[test]
    fn test_multiplication() {
        assert_eq!(calculate("6 * 7"), 42.0);
    }

    #[test]
    fn test_division() {
        assert_eq!(calculate("15 / 3"), 5.0);
    }

    #[test]
    fn test_division_by_zero() {
        assert_eq!(calculate("10 / 0"), 0.0);
    }

    #[test]
    fn test_invalid_expression() {
        assert_eq!(calculate("invalid"), 0.0);
    }
} 