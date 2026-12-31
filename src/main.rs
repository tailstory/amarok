// Clippy style suggestions that use Rust we haven't covered yet.
// Remove these one at a time as each one gets learned.
#![allow(clippy::manual_let_else)]
#![allow(clippy::match_wildcard_for_single_variants)]
#![allow(clippy::uninlined_format_args)]
#![allow(clippy::manual_assert)]

#[derive(Debug)]
enum Token {
    Number(i32),
    Symbol(char),
}

#[derive(Debug)]
enum Tree {
    Number(i32),
    Operation(Box<Tree>, char, Box<Tree>),
}

fn tokenize(text: &str) -> Vec<Token> {
    let mut tokens = Vec::new();
    let mut number = String::new();
    for ch in text.chars() {
        if ch.is_ascii_digit() {
            number.push(ch);
        } else {
            if !number.is_empty() {
                let number_as_number: i32 = number.parse().unwrap();
                tokens.push(Token::Number(number_as_number));
            }
            number.clear();
            if !ch.is_whitespace() {
                tokens.push(Token::Symbol(ch));
            }
        }
    }
    if !number.is_empty() {
        let number_as_number: i32 = number.parse().unwrap();
        tokens.push(Token::Number(number_as_number));
    }
    tokens
}

fn parse_value(tokens: &mut Vec<Token>) -> Tree {
    let first = tokens.remove(0);
    match first {
        Token::Number(number) => Tree::Number(number),
        Token::Symbol('(') => {
            let tree = parse(tokens);
            if matches!(tokens.first(), Some(Token::Symbol(')'))) {
                tokens.remove(0);
            } else {
                panic!("Expected )!");
            }

            tree
        }
        _ => panic!("I don't know that token"),
    }
}

fn parse_product(tokens: &mut Vec<Token>) -> Tree {
    let mut tree = parse_value(tokens);
    while matches!(tokens.first(), Some(Token::Symbol('*' | '/'))) {
        let second = tokens.remove(0);
        let symbol = match second {
            Token::Symbol(symbol) => symbol,
            _ => panic!("I don't know that token"),
        };

        let right = parse_value(tokens);

        tree = Tree::Operation(Box::new(tree), symbol, Box::new(right));
    }
    tree
}

fn parse(tokens: &mut Vec<Token>) -> Tree {
    let mut tree = parse_product(tokens);
    while matches!(tokens.first(), Some(Token::Symbol('+' | '-'))) {
        let second = tokens.remove(0);
        let symbol = match second {
            Token::Symbol(symbol) => symbol,
            _ => panic!("I don't know that token"),
        };

        let right = parse_product(tokens);

        tree = Tree::Operation(Box::new(tree), symbol, Box::new(right));
    }
    tree
}

fn evaluate(tree: Tree) -> i32 {
    match tree {
        Tree::Number(number) => number,
        Tree::Operation(left, symbol, right) => {
            let inner_left = evaluate(*left);
            let inner_right = evaluate(*right);
            match symbol {
                '+' => inner_left + inner_right,
                '-' => inner_left - inner_right,
                '*' => inner_left * inner_right,
                '/' => inner_left / inner_right,
                _ => panic!("I don't know that symbol"),
            }
        }
    }
}

fn main() {
    loop {
        let mut input = String::new();
        std::io::stdin().read_line(&mut input).unwrap();
        if input.is_empty() {
            break
        }
        let mut tokens = tokenize(&input);
        let tree = parse(&mut tokens);
        if !tokens.is_empty() {
            panic!("I didn't expect this: {:?}", tokens);
        }
        println!("{:?}", tree);
        println!("{}", evaluate(tree));
    }
}
