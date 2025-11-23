use std::fmt;

/// Token represents a token in the lua language.
#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    // Literals
    Number(f64),
    String(String),
    True,
    False,
    Nil,

    // Keywords
    And,
    Break,
    Do,
    Else,
    ElseIf,
    End,
    For,
    Function,
    If,
    In,
    Local,
    NilKeyword,
    Not,
    Or,
    Repeat,
    Return,
    Then,
    Until,
    While,

    // Identifiers
    Identifier(String),

    // Operators
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    Caret,
    Hash,
    EqEq,
    TildeEq,
    Lt,
    LtEq,
    Gt,
    GtEq,
    Eq,

    // Delimiters
    Lparen,
    Rparen,
    Lbrace,
    Rbrace,
    Lbracket,
    Rbracket,
    Semicolon,
    Colon,
    Comma,
    Dot,
    DotDot,
    DotDotDot,

    Eof,
}

impl fmt::Display for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Token::Number(n) => write!(f, "{}", n),
            Token::String(s) => write!(f, "String(\"{}\")", s),
            Token::True => write!(f, "True"),
            Token::False => write!(f, "False"),
            Token::Nil => write!(f, "Nil"),
            Token::Identifier(s) => write!(f, "Identifier(\"{}\")", s),
            other => write!(f, "{:?}", other),
        }
    }
}

/// Lexer for the Lua language.
pub struct Lexer {
    source: Vec<char>,
    pos: usize,
    line: usize,
    column: usize,
}

impl Lexer {
    /// Creates a new instance of the `Lexer`.
    ///
    /// # Arguments
    ///
    /// * `input` - A string slice containing the source code to be tokenized.
    ///
    /// # Returns
    ///
    /// A `Lexer` instance initialized with the given input, starting at the
    /// beginning of the source code (position 0), on line 1 and column 1.
    pub fn new(input: &str) -> Self {
        Lexer {
            source: input.chars().collect(),
            pos: 0,
            line: 1,
            column: 1,
        }
    }

    /// Returns the current character at the lexer's position.
    ///
    /// # Returns
    ///
    /// An `Option<char>` containing the current character at the lexer's position,
    /// or `None` if the lexer has reached the end of the input.
    pub fn current(&self) -> Option<char> {
        self.source.get(self.pos).copied()
    }

    /// Returns the character at the lexer's position plus `n`.
    pub fn peek(&self, n: usize) -> Option<char> {
        self.source.get(self.pos + n).copied()
    }

    /// Advances the lexer's position by one character and returns it.
    ///
    /// # Returns
    ///
    /// An `Option<char>` containing the character at the lexer's position before
    /// advancing, or `None` if the lexer has reached the end of the input.
    pub fn advance(&mut self) -> Option<char> {
        let ch = self.current()?;
        self.pos += 1;
        if ch == '\n' {
            self.line += 1;
            self.column = 1;
        } else {
            self.column += 1;
        }
        Some(ch)
    }

    /// Skips whitespace and comments.
    pub fn skip_whitespace_and_comments(&mut self) {
        while let Some(ch) = self.current() {
            match ch {
                ' ' | '\t' | '\r' | '\n' => {
                    self.advance();
                }
                '-' if self.peek(1) == Some('-') => {
                    self.skip_comment();
                }
                _ => break,
            }
        }
    }

    /// Skips a comment.
    fn skip_comment(&mut self) {
        self.advance();
        self.advance();

        if self.current() == Some('[') && self.peek(1) == Some('[') {
            self.advance();
            self.advance();

            while let Some(ch) = self.current() {
                if ch == ']' && self.peek(1) == Some(']') {
                    self.advance();
                    self.advance();
                    break;
                }
                self.advance();
            }
        } else {
            while let Some(ch) = self.current() {
                if ch == '\n' {
                    break;
                }
                self.advance();
            }
        }
    }

    /// Lexes a number.
    ///
    /// Returns a `Token` representing the number.
    ///
    /// # Examples
    ///
    /// ```
    /// let mut lexer = Lexer::new("123");
    /// assert_eq!(lexer.lex_number().unwrap(), Token::Number(123));
    /// ```
    pub fn lex_number(&mut self) -> Result<Token, String> {
        let mut num_str = String::new();

        if self.current() == Some('0') && (self.peek(1) == Some('x') || self.peek(1) == Some('X')) {
            num_str.push(self.advance().unwrap());
            num_str.push(self.advance().unwrap());

            while let Some(ch) = self.current() {
                if ch.is_ascii_hexdigit() {
                    num_str.push(ch);
                    self.advance();
                } else {
                    break;
                }
            }

            let without_prefix = &num_str[2..];
            let _value = i64::from_str_radix(without_prefix, 16)
                .map_err(|_| format!("Invalid hex number: {}", num_str))?;
        }

        while let Some(ch) = self.current() {
            if ch.is_ascii_digit() {
                num_str.push(ch);
                self.advance();
            } else {
                break;
            }
        }

        if self.current() == Some('.') && self.peek(1).map_or(false, |c| c.is_ascii_digit()) {
            num_str.push(self.advance().unwrap());
            while let Some(ch) = self.current() {
                if ch.is_ascii_digit() {
                    num_str.push(ch);
                    self.advance();
                } else {
                    break;
                }
            }
        }

        if let Some(ch) = self.current() {
            if ch == 'e' || ch == 'E' {
                num_str.push(ch);
                self.advance();

                if let Some(sign) = self.current() {
                    if sign == '+' || sign == '-' {
                        num_str.push(sign);
                        self.advance();
                    }
                }

                while let Some(ch) = self.current() {
                    if ch.is_ascii_digit() {
                        num_str.push(ch);
                        self.advance();
                    } else {
                        break;
                    }
                }
            }
        }
        let value = num_str
            .parse::<f64>()
            .map_err(|_| format!("Invalid number: {}", num_str))?;
        Ok(Token::Number(value))
    }

    /// Lexes an identifier or keyword.
    ///
    /// Returns a `Token` representing the identifier or keyword.
    ///
    /// # Examples
    ///
    /// ```
    /// let mut lexer = Lexer::new("hello");
    /// assert_eq!(lexer.lex_identifier_or_keyword(), Token::Identifier("hello".to_string()));
    /// ```
    fn lex_identifier_or_keyword(&mut self) -> Token {
        let mut ident = String::new();

        while let Some(ch) = self.current() {
            if ch.is_alphanumeric() || ch == '_' {
                ident.push(ch);
                self.advance();
            } else {
                break;
            }
        }

        match ident.as_str() {
            "and" => Token::And,
            "break" => Token::Break,
            "do" => Token::Do,
            "else" => Token::Else,
            "elseif" => Token::ElseIf,
            "end" => Token::End,
            "false" => Token::False,
            "for" => Token::For,
            "function" => Token::Function,
            "if" => Token::If,
            "in" => Token::In,
            "local" => Token::Local,
            "nil" => Token::NilKeyword,
            "not" => Token::Not,
            "or" => Token::Or,
            "repeat" => Token::Repeat,
            "return" => Token::Return,
            "then" => Token::Then,
            "true" => Token::True,
            "until" => Token::Until,
            "while" => Token::While,
            _ => Token::Identifier(ident),
        }
    }

    /// Lexes a string literal.
    ///
    /// Returns a `Token` representing the string literal.
    ///
    /// # Examples
    ///
    /// ```
    /// let mut lexer = Lexer::new("\"hello\"");
    /// assert_eq!(lexer.lex_string('"'), Ok(Token::String("hello".to_string())));
    /// ```
    fn lex_string(&mut self, quote: char) -> Result<Token, String> {
        self.advance();
        let mut string = String::new();

        loop {
            match self.current() {
                None => return Err("Unterminated string".to_string()),
                Some(ch) if ch == quote => {
                    self.advance();
                    break;
                }
                Some('\\') => {
                    self.advance();
                    match self.current() {
                        Some('n') => {
                            string.push('\n');
                            self.advance();
                        }
                        Some('t') => {
                            string.push('\t');
                            self.advance();
                        }
                        Some('r') => {
                            string.push('\r');
                            self.advance();
                        }
                        Some('\\') => {
                            string.push('\\');
                            self.advance();
                        }
                        Some('"') => {
                            string.push('"');
                            self.advance();
                        }
                        Some('\'') => {
                            string.push('\'');
                            self.advance();
                        }
                        Some(ch) => {
                            return Err(format!("Invalid escape sequence: \\{}", ch));
                        }
                        None => return Err("Unterminated string".to_string()),
                    }
                }
                Some(ch) => {
                    string.push(ch);
                    self.advance();
                }
            }
        }
        Ok(Token::String(string))
    }

    /// Lex a token from the input stream.
    pub fn next_token(&mut self) -> Result<Token, String> {
        self.skip_whitespace_and_comments();

        let ch = match self.current() {
            Some(c) => c,
            None => return Ok(Token::Eof),
        };

        if ch.is_ascii_digit() {
            return self.lex_number();
        }

        if ch.is_ascii_alphabetic() || ch == '_' {
            return Ok(self.lex_identifier_or_keyword());
        }

        if ch == '"' || ch == '\'' {
            return self.lex_string(ch);
        }

        let token = match ch {
            '+' => {
                self.advance();
                Token::Plus
            }
            '-' => {
                self.advance();
                Token::Minus
            }
            '*' => {
                self.advance();
                Token::Star
            }
            '/' => {
                self.advance();
                Token::Slash
            }
            '%' => {
                self.advance();
                Token::Percent
            }
            '^' => {
                self.advance();
                Token::Caret
            }
            '#' => {
                self.advance();
                Token::Hash
            }
            '=' => {
                self.advance();
                if self.current() == Some('=') {
                    self.advance();
                    Token::EqEq
                } else {
                    Token::Eq
                }
            }
            '~' => {
                self.advance();
                if self.current() == Some('=') {
                    self.advance();
                    Token::TildeEq
                } else {
                    return Err("Unexpected character '~'".to_string());
                }
            }
            '<' => {
                self.advance();
                if self.current() == Some('=') {
                    self.advance();
                    Token::LtEq
                } else {
                    Token::Lt
                }
            }
            '>' => {
                self.advance();
                if self.current() == Some('=') {
                    self.advance();
                    Token::GtEq
                } else {
                    Token::Gt
                }
            }
            '(' => {
                self.advance();
                Token::Lparen
            }
            ')' => {
                self.advance();
                Token::Rparen
            }
            '{' => {
                self.advance();
                Token::Lbrace
            }
            '}' => {
                self.advance();
                Token::Rbrace
            }
            '[' => {
                self.advance();
                Token::Lbracket
            }
            ']' => {
                self.advance();
                Token::Rbracket
            }
            ';' => {
                self.advance();
                Token::Semicolon
            }
            ':' => {
                self.advance();
                Token::Colon
            }
            ',' => {
                self.advance();
                Token::Comma
            }
            '.' => {
                self.advance();
                if self.current() == Some('.') {
                    self.advance();
                    if self.current() == Some('.') {
                        self.advance();
                        Token::DotDotDot
                    } else {
                        Token::DotDot
                    }
                } else {
                    Token::Dot
                }
            }
            _ => {
                return Err(format!("Unexpected character '{}'", ch));
            }
        };
        Ok(token)
    }
}
