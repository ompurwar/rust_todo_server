use std::f32::consts::E;

use super::tokenizer::{self, Token, TokenTypes, UNARYOPERATORS};
use bson::de;
use log::{debug, error, info};

use serde::{Deserialize, Serialize};
use tokio::sync::oneshot::error;

pub struct Parser<'a> {
    string: &'a str,
    tokenizer: tokenizer::Tokenizer<'a>,
    lookahead: Option<Token>,
}

impl<'a> Parser<'a> {
    pub fn new() -> Self {
        let initial_string: &'a str = "";
        Parser {
            string: initial_string, /* initialize fields if there are any */
            tokenizer: tokenizer::Tokenizer::new(),
            lookahead: None,
        }
    }
    fn eat(&mut self, expected_token_type: TokenTypes) -> Result<Token, String> {
        // Check if the current token is of the expected type
        // If it is, consume it and move to the next token
        // If it is not, raise an error
        debug!("EATING {:?}", expected_token_type,);
        let lookahead = self.lookahead.clone();

        match lookahead {
            None => {
                let panic = format!(
                    "Unexpected end of input, expected: {:?}",
                    expected_token_type
                );
                error!("{}", panic);
                Err(panic)
            }
            Some(token) => {
                if token.token_type != expected_token_type {
                    let a = format!(
                        "Unexpected token: {:?},expected: {:?}",
                        token.value, expected_token_type
                    );
                    error!("{}", a);
                    Err(a)
                } else {
                    debug!("EAT {:?}", token,);
                    self.lookahead = self.tokenizer.get_next_token();
                    Ok(token)
                }
            }
        }
    }

    pub fn parse(&mut self, input: &'a str) -> Result<Program, String> {
        // Logic to parse the input string

        self.string = input;
        self.tokenizer.init(input.trim());

        // prime the tokenizer to obtain the first token
        // which is our lookahead token, the lookahead is used for predictive parsing
        self.lookahead = self.tokenizer.get_next_token();

        // Parse recursively starting from the main entry point, the Program:
        self.program()
    }

    fn program(&mut self) -> Result<Program, String> {
        // Implementation of what a program method should do
        Ok(Program {
            node_type: NodeTypes::ExpressionStatements,
            body: self.statements()?,
        })
    }
    fn statements(&mut self) -> Result<Vec<Statement>, String> {
        // Implementation of what a program method should do
        let mut expressions: Vec<Statement> = vec![];
        while self.lookahead.is_some() {
            debug!("STATEMENTS {:?}", self.lookahead.clone().unwrap().value);
            match self.statement() {
                Ok(statement) => {
                    expressions.push(statement);
                }
                Err(err) => return Err(err),
            }
        }
        Ok(expressions)
    }

    // STATEMENT
    // : AssignmentStatement
    fn statement(&mut self) -> Result<Statement, String> {
        let res: Result<Statement, String>;
        match self.lookahead.clone() {
            Some(token) => match token.token_type {
                TokenTypes::IDENTIFIER => {
                    res = self.assignment_statement();
                    debug!("EATING ;",);
                }
                _ => {
                    let msg = format!("Unexpected Statement Production: {:?}", token);
                    error!("{}", msg);
                    return Err(msg);
                }
            },
            None => {
                let msg = format!("Unexpected end of input");
                error!("{}", msg);
                return Err(msg);
            }
        }
        self.eat(TokenTypes::SEMICOLON)?;
        return res;
    }

    // AssignmentStatement
    // : Identifier EQUALS Expression
    fn assignment_statement(&mut self) -> Result<Statement, String> {
        debug!(
            "ASSIGNMENT STATEMENT {:?}",
            self.lookahead.clone().unwrap().value
        );
        let identifier = self.identifier();
        let operator = self.eat(TokenTypes::EQUALS)?;
        let right: Expressions;
        match operator.token_type {
            TokenTypes::EQUALS => {
                right = self.expression()?;
            }
            _ => {
                let msg = format!("Unexpected Assignment Statement Production: {:?}", operator);
                error!("{}", msg);
                return Err(msg);
            }
        }
        return Ok(Statement {
            node_type: NodeTypes::AssignmentStatement,
            expression: Some(Expressions::Assignment {
                left: Box::new(identifier),
                right: Box::new(right),
            }),
        });
    }

    // Expression
    // | BinaryExpression
    // | UnaryExpression
    // ;

    fn expression(&mut self) -> Result<Expressions, String> {
        // Implementation of what a program method should do

        match self.lookahead.clone() {
            Some(token) => match token.token_type {
                TokenTypes::NUMBER => {
                    return Ok(self.numeric_literal());
                }
                TokenTypes::STRING => {
                    return Ok(self.string_literal());
                }
                TokenTypes::PREINCREMENT => {
                    return Ok(self.unary_expression());
                }
                // TokenTypes::PLUS => {
                //     return Ok(self.unary_expression());
                // }
                TokenTypes::IDENTIFIER => {
                    return Ok(self.identifier());
                }
                _ => {
                    let msg = format!("Unexpected Expression Production: {:?}", token);
                    error!("{}", msg);
                    return Err(msg);
                }
            },
            None => {
                let msg = format!("Unexpected end of input");
                error!("{}", msg);
                Err(msg)
            }
        }
    }

    /**
     * Literal
     * : NumericLiteral
     * | StringLiteral
     */
    fn literal(&mut self) -> Result<Expressions, String> {
        debug!("LITERAL {:?}", self.lookahead.clone().unwrap().value);
        match &self.lookahead {
            Some(token) => match token.token_type {
                TokenTypes::NUMBER => Ok(self.numeric_literal()),
                TokenTypes::STRING => Ok(self.string_literal()),
                _ => {
                    let msg = format!("Unexpected Literal Production: {:?}", token);
                    error!("{}", msg);
                    Err(msg)
                }
            },
            None => {
                let msg = format!("Unexpected end of input");
                error!("{}", msg);
                Err(msg)
            }
        }
    }
    fn identifier(&mut self) -> Expressions {
        let token = self.eat(TokenTypes::IDENTIFIER).unwrap();
        match token.token_type {
            TokenTypes::IDENTIFIER => {
                return Expressions::Identifier(token.value.clone());
            }
            _ => {
                let msg = format!("Unexpected Identifier Production: {:?}", token);
                error!("{}", msg);
                panic!("{}", msg);
            }
        }
    }
    /***
     * NUmericLiteral
     *  : NUMBER
     *  ;
     */
    fn numeric_literal(&mut self) -> Expressions {
        let token = self.eat(TokenTypes::NUMBER).unwrap();
        return Expressions::Integer(token.value.parse::<i64>().unwrap());
    }
    /***
     * StringLiteral
     *  : STRING
     *  ;
     */
    fn string_literal(&mut self) -> Expressions {
        let token = self.eat(TokenTypes::STRING).unwrap();
        return Expressions::StringLiteral(
            token
                .value
                .clone()
                .strip_prefix("'")
                .unwrap()
                .strip_suffix("'")
                .unwrap()
                .to_string(),
        );
    }

    /***
     * PLUS
     *  : '
     *  ;
     */
    fn unary_expression(&mut self) -> Expressions {
        let operator = self.eat(TokenTypes::PREINCREMENT).unwrap();
        let operand = self.eat(TokenTypes::NUMBER).unwrap();
        return Expressions::Unary {
            operator: operator.value.clone(),
            operand: Box::new(Expressions::Integer(operand.value.parse::<i64>().unwrap())),
        };
    }
}

#[derive(Debug, Serialize, Deserialize)]

pub enum NodeTypes {
    Program,
    ExpressionStatements,
    ExpressionStatement,
    AssignmentStatement,
    NumericLiteral,
    Identifier,
    StringLiteral,
    BinaryExpression,
    UnaryExpression,
}

#[derive(Debug, Serialize)]
pub enum Expressions {
    Empty,
    Integer(i64),
    Float(f64),
    Text(String),
    Unary {
        operator: String,
        operand: Box<Expressions>,
    },
    Binary {
        operator: String,
        left: Box<Expressions>,
        right: Box<Expressions>,
    },
    Assignment {
        left: Box<Expressions>, // Typically an Identifier in most cases
        right: Box<Expressions>,
    },
    Identifier(String),
    StringLiteral(String),
}
#[derive(Debug, Serialize)]
pub struct Statement {
    node_type: NodeTypes,
    expression: Option<Expressions>,
}

#[derive(Debug, Serialize)]
pub struct Program {
    node_type: NodeTypes,
    body: Vec<Statement>,
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn test_new_language() {
        let parser = Parser::new();
        // Assert conditions or attributes here if any; for now, it's just instantiation
        // assert_eq!(1, 1); // Dummy assertion, replace with actual checks
    }

    #[test]
    fn test_parse() {
        // Since parse currently only prints, we can't assert on output without capturing it
        // So we are just ensuring it doesn't crash
        let mut parser = Parser::new();
        let input = "3245".to_string();
        let ast = parser.parse(&input);
        println!("{:#?}", ast);
    }
}
