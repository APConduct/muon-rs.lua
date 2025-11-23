use muon_ast::Stmt;
use muon_lexer::Token;

pub struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Parser { tokens, pos: 0 }
    }

    fn current(&self) -> &Token {
        self.tokens.get(self.pos).unwrap_or(&Token::Eof)
    }

    fn peek(&self, n: usize) -> &Token {
        self.tokens.get(self.pos + n).unwrap_or(&Token::Eof)
    }

    fn advance(&mut self) -> Token {
        let token = self.current().clone();
        self.pos += 1;
        token
    }

    fn expect(&mut self, expected: Token) -> Result<(), String> {
        if self.current() == &expected {
            self.advance();
            Ok(())
        } else {
            Err(format!(
                "Expected {:?}, found {:?}",
                expected,
                self.current()
            ))
        }
    }

    fn at_end(&self) -> bool {
        self.current() == &Token::Eof
    }

    pub fn parse_program(&mut self) -> Result<(), String> {
        todo!()
    }

    fn parse_statement(&mut self) -> Result<Stmt, String> {
        todo!()
    }

    fn parse_return(&mut self) -> Result<Stmt, String> {
        todo!()
    }

    fn parse_local(&mut self) -> Result<Stmt, String> {
        todo!()
    }

    fn parse_local_function(&mut self) -> Result<Stmt, String> {
        todo!()
    }

    fn parse_function_statement(&mut self) -> Result<Stmt, String> {
        todo!()
    }

    fn parse_assign(&mut self) -> Result<Stmt, String> {
        todo!()
    }

    fn parse_if(&mut self) -> Result<Stmt, String> {
        todo!()
    }

    fn parse_while(&mut self) -> Result<Stmt, String> {
        todo!()
    }

    fn parse_block(&mut self) -> Result<Stmt, String> {
        todo!()
    }

    fn parse_expression(&mut self) -> Result<muon_ast::Expr, String> {
        todo!()
    }

    fn parse_expr_bp(&mut self, precedence: u8) -> Result<muon_ast::Expr, String> {
        todo!()
    }

    fn parse_prefix(&mut self, token: Token) -> Result<muon_ast::Expr, String> {
        todo!()
    }

    fn parse_function_expr(&mut self) -> Result<muon_ast::Expr, String> {
        todo!()
    }

    fn parse_call(&mut self, callee: muon_ast::Expr) -> Result<muon_ast::Expr, String> {
        todo!()
    }

    fn infix_binding_power(op: &Token) -> u8 {
        todo!()
    }

    fn prefix_binding_power(op: &Token) -> u8 {
        todo!()
    }
}
