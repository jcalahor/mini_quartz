use crate::expr::Expr;

#[derive(Debug)]
pub struct Parser<'a> {
    chars: Vec<char>,
    pos: usize,
    _marker: std::marker::PhantomData<&'a ()>,
}

impl<'a> Parser<'a> {
    pub fn new(input: &'a str) -> Self {
        Self {
            chars: input.chars().collect(),
            pos: 0,
            _marker: std::marker::PhantomData,
        }
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    fn next(&mut self) -> Option<char> {
        let c = self.peek();
        self.pos += 1;
        c
    }

    fn consume_whitespace(&mut self) {
        while matches!(self.peek(), Some(' ')) {
            self.pos += 1;
        }
    }

    // ---------------------------
    // ENTRY POINT
    // ---------------------------
    pub fn parse_expr(&mut self) -> Expr {
        self.parse_add_sub()
    }

    // + and -
    fn parse_add_sub(&mut self) -> Expr {
        let mut node = self.parse_mul_div();

        loop {
            self.consume_whitespace();
            match self.peek() {
                Some('+') => {
                    self.next();
                    let rhs = self.parse_mul_div();
                    node = Expr::Add(Box::new(node), Box::new(rhs));
                }
                Some('-') => {
                    self.next();
                    let rhs = self.parse_mul_div();
                    node = Expr::Sub(Box::new(node), Box::new(rhs));
                }
                _ => break,
            }
        }

        node
    }

    // * and /
    fn parse_mul_div(&mut self) -> Expr {
        let mut node = self.parse_primary();

        loop {
            self.consume_whitespace();
            match self.peek() {
                Some('*') => {
                    self.next();
                    let rhs = self.parse_primary();
                    node = Expr::Mul(Box::new(node), Box::new(rhs));
                }
                Some('/') => {
                    self.next();
                    let rhs = self.parse_primary();
                    node = Expr::Div(Box::new(node), Box::new(rhs));
                }
                _ => break,
            }
        }

        node
    }

    // numbers, identifiers, parentheses
    fn parse_primary(&mut self) -> Expr {
        self.consume_whitespace();

        match self.peek() {
            Some('(') => {
                self.next(); // consume (
                let expr = self.parse_expr();
                self.next(); // consume )
                expr
            }

            Some(c) if c.is_ascii_digit() => self.parse_number(),

            Some(_) => self.parse_ident(),

            None => panic!("unexpected end"),
        }
    }

    fn parse_number(&mut self) -> Expr {
        let mut num = String::new();

        while let Some(c) = self.peek() {
            if c.is_ascii_digit() || c == '.' {
                num.push(c);
                self.next();
            } else {
                break;
            }
        }

        Expr::Const(num.parse::<f32>().unwrap())
    }

    fn parse_ident(&mut self) -> Expr {
        let mut name = String::new();

        while let Some(c) = self.peek() {
            if c.is_alphanumeric() || c == '_' {
                name.push(c);
                self.next();
            } else {
                break;
            }
        }

        Expr::Ref(Box::leak(name.into_boxed_str()))
    }
}
