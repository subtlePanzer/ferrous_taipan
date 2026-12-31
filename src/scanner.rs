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
    Slash,
    Star,

    // One or two character tokens.
    Bang,
    BangEq,
    Eq,
    EqEq,
    GT,
    GTEq,
    LT,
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

    // Other
    Err,
    EOF,
}

pub struct Token {
    pub line: i64,

    pub lexeme: String,
    pub token_type: TokenType,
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

    pub fn scan_next_token(&mut self) -> Token {
        // temp pub
        if !self.is_init {
            panic!("Uninitialised scanner"); // handle more gracefully in case user does this
        }

        self.start = self.current;

        if self.is_at_end() {
            return self.make_token(TokenType::EOF);
        }

        self.error_token("Unexpected character.")
    }

    pub fn init_scanner(&mut self, src: &str) {
        self.src = Some(src.to_string());
        self.start = 0;
        self.current = 0;
        self.line = 1;

        self.is_init = true;
    }
}
