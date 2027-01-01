pub struct Scanner {
    src: Option<String>,

    start: usize,
    current: usize,
    line: i64,

    is_init: bool,
}

#[repr(u8)]
#[derive(PartialEq, Clone, Copy)]
pub enum TokenType {
    // Single-character tokens.
    LeftParen,
    RightParen,
    LeftBrace,
    RightBrace,
    Comma,
    Dot,
    Minus,
    Plus,
    Semicolon,
    Colon,
    Slash,
    Star,
    Question,

    // One or two character tokens.
    Bang,
    BangEq,
    Eq,
    EqEq,
    GT,
    RightShift,
    GTEq,
    LT,
    LeftShift,
    LTEq,

    // Literals.
    Identifier,
    String,
    Number,

    // Keywords.
    And,
    Class,
    Else,
    False,
    For,
    Fun,
    If,
    Nil,
    Or,
    Print,
    Return,
    Super,
    This,
    True,
    Var,
    While,
    Switch,
    Case,
    Default,

    // Other
    Err,
    EOF,
}

pub struct Token {
    pub line: i64,

    pub lexeme: String,
    pub token_type: TokenType,
}

fn is_digit(c: Option<char>) -> bool {
    match c {
        Some(c) => c >= '0' && c <= '9',
        None => false,
    }
}

fn is_alpha(c: Option<char>) -> bool {
    match c {
        Some(c) => (c >= 'a' && c <= 'z') || (c >= 'A' && c <= 'Z') || c == '_',
        None => false,
    }
}

fn is_alphanumeric(c: Option<char>) -> bool {
    match c {
        Some(_) => is_digit(c) || is_alpha(c),
        None => false,
    }
}

impl Scanner {
    pub fn new() -> Scanner {
        Scanner {
            src: None,
            start: 0,
            current: 0,
            line: 0,

            is_init: false,
        }
    }

    pub fn scan_next_token(&mut self) -> Token {
        if !self.is_init {
            panic!("Uninitialised scanner"); // handle more gracefully in case user does this
        }

        self.skip_ws();

        self.start = self.current;

        if self.is_at_end() {
            return self.make_token(TokenType::EOF);
        }

        let c = self.advance_char();

        if is_digit(c) {
            return self.make_number();
        }

        if is_alpha(c) {
            return self.make_identifier();
        }

        match c.expect("Get next char") {
            '(' => self.make_token(TokenType::LeftParen),
            ')' => self.make_token(TokenType::RightParen),
            '{' => self.make_token(TokenType::LeftBrace),
            '}' => self.make_token(TokenType::RightBrace),
            ';' => self.make_token(TokenType::Semicolon),
            ':' => self.make_token(TokenType::Colon),
            ',' => self.make_token(TokenType::Comma),
            '.' => self.make_token(TokenType::Dot),
            '-' => self.make_token(TokenType::Minus),
            '+' => self.make_token(TokenType::Plus),
            '/' => self.make_token(TokenType::Slash),
            '*' => self.make_token(TokenType::Star),
            '?' => self.make_token(TokenType::Question),

            '!' => {
                let does_next_match: bool = self.match_next('=');
                self.make_token(if does_next_match {
                    TokenType::BangEq
                } else {
                    TokenType::Bang
                })
            }
            '=' => {
                let does_next_match: bool = self.match_next('=');
                self.make_token(if does_next_match {
                    TokenType::EqEq
                } else {
                    TokenType::Eq
                })
            }
            '<' => {
                let does_match_eq: bool = self.match_next('=');
                let does_match_lt: bool = self.match_next('<');
                self.make_token(if does_match_eq {
                    TokenType::LTEq
                } else if does_match_lt {
                    TokenType::LeftShift
                } else {
                    TokenType::LT
                })
            }
            '>' => {
                let does_match_eq: bool = self.match_next('=');
                let does_match_gt: bool = self.match_next('>');

                self.make_token(if does_match_eq {
                    TokenType::GTEq
                } else if does_match_gt {
                    TokenType::RightShift
                } else {
                    TokenType::GT
                })
            }

            '"' => self.make_string_token(),

            _ => self.error_token("Unexpected character."),
        }
    }

    fn is_at_end(&self) -> bool {
        self.current >= self.src.as_ref().expect("Check length").len()
    }

    fn make_token(&self, token_type: TokenType) -> Token {
        let len = self.start..self.current;
        let slice = self
            .src
            .as_deref()
            .expect("Get source")
            .get(len)
            .expect("Get string slice")
            .to_string();

        Token {
            token_type: token_type,
            lexeme: slice.to_string(),
            line: self.line,
        }
    }

    fn error_token(&self, msg: &'static str) -> Token {
        Token {
            token_type: TokenType::Err,
            lexeme: msg.to_string(),
            line: self.line,
        }
    }

    fn advance_char(&mut self) -> Option<char> {
        self.current += 1;

        self.src
            .as_deref()
            .expect("Get src")
            .chars()
            .nth(self.current - 1)
    }

    fn match_next(&mut self, c: char) -> bool {
        if self.is_at_end() {
            return false;
        }

        let next = self
            .src
            .as_deref()
            .expect("Get src")
            .chars()
            .nth(self.current - 1)
            .expect("Get curr char");

        if next != c {
            return false;
        }

        self.current += 1;

        true
    }

    fn skip_ws(&mut self) {
        loop {
            let c = self.peek();
            match c {
                Some(' ') | Some('\r') | Some('\t') => {
                    self.advance_char();
                }
                Some('\n') => {
                    self.line += 1;
                    self.advance_char();
                }
                Some('/') => {
                    if self.peek_next() == Some('/') {
                        while self.peek() != Some('\n') && self.peek() != None {
                            self.advance_char();
                        }
                    } else {
                        return;
                    }
                }
                _ => return,
            }
        }
    }

    fn peek(&self) -> Option<char> {
        self.src
            .as_deref()
            .expect("Get src")
            .chars()
            .nth(self.current)
    }

    fn peek_next(&self) -> Option<char> {
        self.src
            .as_deref()
            .expect("Get source")
            .chars()
            .nth(self.current + 1)
    }

    fn make_string_token(&mut self) -> Token {
        // TODO: String interpolation
        while self.peek() != Some('"') && self.peek() != None {
            if self.peek() == Some('\n') {
                self.line += 1;
                self.advance_char();
            }
        }

        if self.is_at_end() {
            self.error_token("Unterminated string.")
        } else {
            self.make_token(TokenType::String)
        }
    }

    pub fn init_scanner(&mut self, src: &str) {
        self.src = Some(src.to_string());
        self.start = 0;
        self.current = 0;
        self.line = 1;

        self.is_init = true;
    }

    fn make_number(&mut self) -> Token {
        while is_digit(self.peek()) {
            self.advance_char();
        }

        if self.peek() == Some('.') && is_digit(self.peek_next()) {
            self.advance_char();

            while is_digit(self.peek()) {
                self.advance_char();
            }
        }

        self.make_token(TokenType::Number)
    }

    fn make_identifier(&mut self) -> Token {
        while is_alphanumeric(self.peek()) {
            self.advance_char();
        }

        self.make_token(self.get_identifier_type())
    }

    fn get_identifier_type(&self) -> TokenType {
        match self.get_start_char(0) {
            'a' => self.check_keyword(1, "nd", TokenType::And),
            'd' => self.check_keyword(1, "efault", TokenType::Default),
            'e' => self.check_keyword(1, "lse", TokenType::Else),
            'i' => self.check_keyword(1, "f", TokenType::If),
            'n' => self.check_keyword(1, "il", TokenType::Nil),
            'o' => self.check_keyword(1, "r", TokenType::Or),
            'p' => self.check_keyword(1, "rint", TokenType::Print),
            'r' => self.check_keyword(1, "eturn", TokenType::Return),
            'v' => self.check_keyword(1, "ar", TokenType::Var),
            'w' => self.check_keyword(1, "hile", TokenType::While),

            'c' => {
                if self.current - self.start > 1 {
                    match self.get_start_char(1) {
                        'a' => self.check_keyword(1, "ase", TokenType::Case),
                        'l' => self.check_keyword(1, "lass", TokenType::Class),

                        _ => TokenType::Identifier,
                    }
                } else {
                    TokenType::Identifier
                }
            }

            'f' => {
                if self.current - self.start > 1 {
                    match self.get_start_char(1) {
                        'a' => self.check_keyword(2, "lse", TokenType::False),
                        'o' => self.check_keyword(2, "r", TokenType::For),
                        'u' => self.check_keyword(2, "n", TokenType::Fun),

                        _ => TokenType::Identifier,
                    }
                } else {
                    TokenType::Identifier
                }
            }

            's' => {
                if self.current - self.start > 1 {
                    match self.get_start_char(1) {
                        'u' => self.check_keyword(2, "per", TokenType::Super),
                        'w' => self.check_keyword(2, "itch", TokenType::Switch),
                        _ => TokenType::Identifier,
                    }
                } else {
                    TokenType::Identifier
                }
            }

            't' => {
                if self.current - self.start > 1 {
                    match self.get_start_char(1) {
                        'h' => self.check_keyword(2, "is", TokenType::This),
                        'r' => self.check_keyword(2, "ue", TokenType::True),

                        _ => TokenType::Identifier,
                    }
                } else {
                    TokenType::Identifier
                }
            }

            _ => TokenType::Identifier,
        }
    }

    fn get_start_char(&self, offset: usize) -> char {
        self.src
            .as_deref()
            .expect("Get source")
            .chars()
            .nth(self.start + offset)
            .expect("Get start character of lexeme")
    }

    fn check_keyword(&self, start: usize, rest: &str, token_type: TokenType) -> TokenType {
        let len = rest.chars().count();

        let slice: String = self
            .src
            .as_deref()
            .expect("Get source")
            .chars()
            .skip(start)
            .take(len)
            .collect();

        if self.current - self.start == start + len && slice == rest {
            token_type
        } else {
            TokenType::Identifier
        }
    }
}
