use std::collections::HashMap;
use std::io::{self, Write};

// ============================================================
// 1. ЛЕКСЕР (ТОКЕНЫ)
// ============================================================

#[derive(Debug, Clone, PartialEq)]
enum Token {
    // Литералы
    Number(i64),
    Float(f64),
    Text(String),
    True,
    False,
    None,

    // Идентификаторы (переменные)
    Ident(String),

    // Ключевые слова TOP!
    If,
    Else,
    When,
    Why,
    For,
    In,
    Or,
    And,
    Not,

    // Типы (для аннотаций)
    TypeNumbers,
    TypeWords,
    TypeSherlock,
    TypeCollections,
    TypeNottype,

    // Разделители и операторы
    Semicolon,      // ;
    Comma,          // ,
    LParen,         // (
    RParen,          // )
    LBrace,         // {
    RBrace,         // }
    Assign,         // =
    Eq,             // ==
    Neq,            // !=
    Lt,             // <
    Gt,             // >
    Le,             // <=
    Ge,             // >=
    Plus,           // +
    Minus,          // -
    Star,           // *
    Slash,          // /
    Colon,          // :

    Eof,
}

struct Lexer {
    chars: Vec<char>,
    pos: usize,
}

impl Lexer {
    fn new(input: &str) -> Self {
        Lexer {
            chars: input.chars().collect(),
            pos: 0,
        }
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    fn advance(&mut self) -> Option<char> {
        let c = self.peek();
        if c.is_some() {
            self.pos += 1;
        }
        c
    }

    fn skip_whitespace(&mut self) {
        while let Some(c) = self.peek() {
            if c.is_whitespace() {
                self.advance();
            } else if c == '#' {
                // Комментарий до конца строки
                while let Some(ch) = self.advance() {
                    if ch == '\n' {
                        break;
                    }
                }
            } else {
                break;
            }
        }
    }

    fn read_number(&mut self) -> Token {
        let mut s = String::new();
        let mut is_float = false;

        while let Some(c) = self.peek() {
            if c.is_ascii_digit() {
                s.push(self.advance().unwrap());
            } else if c == '.' && !is_float {
                is_float = true;
                s.push(self.advance().unwrap());
            } else {
                break;
            }
        }

        if is_float {
            Token::Float(s.parse().unwrap_or(0.0))
        } else {
            Token::Number(s.parse().unwrap_or(0))
        }
    }

    fn read_ident(&mut self) -> Token {
        let mut s = String::new();
        while let Some(c) = self.peek() {
            if c.is_alphanumeric() || c == '_' {
                s.push(self.advance().unwrap());
            } else {
                break;
            }
        }

        // Нечувствительность к регистру: приводим к нижнему регистру для ключевых слов,
        // но идентификаторы сохраняем как есть (потом всё равно будем сравнивать в нижнем регистре)
        let lower = s.to_lowercase();
        match lower.as_str() {
            "if" => Token::If,
            "else" => Token::Else,
            "when" => Token::When,
            "why" => Token::Why,
            "for" => Token::For,
            "in" => Token::In,
            "or" => Token::Or,
            "and" => Token::And,
            "not" => Token::Not,
            "true" => Token::True,
            "false" => Token::False,
            "none" => Token::None,
            "numbers" => Token::TypeNumbers,
            "words" => Token::TypeWords,
            "sherlock" => Token::TypeSherlock,
            "collections" => Token::TypeCollections,
            "nottype" => Token::TypeNottype,
            _ => Token::Ident(s), // сохраняем оригинал, но сравнивать будем в нижнем регистре
        }
    }

    fn read_text(&mut self) -> Token {
        // Предполагаем, что открывающая кавычка уже съедена
        let mut s = String::new();
        while let Some(c) = self.peek() {
            if c == '"' {
                self.advance();
                break;
            } else if c == '\\' {
                self.advance();
                if let Some(esc) = self.advance() {
                    match esc {
                        'n' => s.push('\n'),
                        't' => s.push('\t'),
                        _ => s.push(esc),
                    }
                }
            } else {
                s.push(self.advance().unwrap());
            }
        }
        Token::Text(s)
    }

    fn next_token(&mut self) -> Token {
        self.skip_whitespace();

        match self.peek() {
            None => Token::Eof,
            Some(c) => match c {
                ';' => { self.advance(); Token::Semicolon }
                ',' => { self.advance(); Token::Comma }
                '(' => { self.advance(); Token::LParen }
                ')' => { self.advance(); Token::RParen }
                '{' => { self.advance(); Token::LBrace }
                '}' => { self.advance(); Token::RBrace }
                ':' => { self.advance(); Token::Colon }
                '+' => { self.advance(); Token::Plus }
                '-' => { self.advance(); Token::Minus }
                '*' => { self.advance(); Token::Star }
                '/' => { self.advance(); Token::Slash }
                '=' => {
                    self.advance();
                    if self.peek() == Some('=') {
                        self.advance();
                        Token::Eq
                    } else {
                        Token::Assign
                    }
                }
                '!' => {
                    self.advance();
                    if self.peek() == Some('=') {
                        self.advance();
                        Token::Neq
                    } else {
                        panic!("Ожидался '=' после '!'");
                    }
                }
                '<' => {
                    self.advance();
                    if self.peek() == Some('=') {
                        self.advance();
                        Token::Le
                    } else {
                        Token::Lt
                    }
                }
                '>' => {
                    self.advance();
                    if self.peek() == Some('=') {
                        self.advance();
                        Token::Ge
                    } else {
                        Token::Gt
                    }
                }
                '"' => {
                    self.advance(); // съедаем открывающую кавычку
                    self.read_text()
                }
                c if c.is_ascii_digit() => self.read_number(),
                c if c.is_alphabetic() || c == '_' => self.read_ident(),
                _ => panic!("Неизвестный символ: {}", c),
            },
        }
    }

    fn tokenize(mut self) -> Vec<Token> {
        let mut tokens = Vec::new();
        loop {
            let tok = self.next_token();
            if tok == Token::Eof {
                tokens.push(Token::Eof);
                break;
            }
            tokens.push(tok);
        }
        tokens
    }
}

// ============================================================
// 2. AST (АБСТРАКТНОЕ СИНТАКСИЧЕСКОЕ ДЕРЕВО)
// ============================================================

#[derive(Debug, Clone)]
enum Expr {
    Number(i64),
    Float(f64),
    Text(String),
    Bool(bool),
    None,
    Variable(String), // имя в нижнем регистре
    Binary(Box<Expr>, BinOp, Box<Expr>),
    Unary(UnOp, Box<Expr>),
    Call(String, Vec<Expr>), // например, collections(...)
}

#[derive(Debug, Clone, Copy)]
enum BinOp {
    Add, Sub, Mul, Div,
    Eq, Neq, Lt, Gt, Le, Ge,
    And, Or,
}

#[derive(Debug, Clone, Copy)]
enum UnOp {
    Not,
    Neg,
}

#[derive(Debug, Clone)]
enum Stmt {
    // Объявление переменной с типом: numbers n = 5;
    Let {
        name: String,     // в нижнем регистре
        ty: TypeAnnot,
        value: Expr,
    },
    // Присваивание: n = 10;
    Assign {
        name: String,
        value: Expr,
    },
    // Выражение (например, вызов функции или просто литерал)
    Expr(Expr),
    // Условие: if <cond> { ... } else { ... }
    // when — это синоним if, why — это синоним if, но с выводом условия
    If {
        cond: Expr,
        then_branch: Vec<Stmt>,
        else_branch: Option<Vec<Stmt>>,
        is_why: bool, // если true, печатаем значение cond перед выполнением
    },
    // Цикл: for i in collections(1, n + 1) { ... }
    For {
        var: String,
        iterable: Expr,
        body: Vec<Stmt>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum TypeAnnot {
    Numbers,
    Words,
    Sherlock,
    Collections,
    Nottype,
}

// ============================================================
// 3. ПАРСЕР
// ============================================================

struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    fn new(tokens: Vec<Token>) -> Self {
        Parser { tokens, pos: 0 }
    }

    fn peek(&self) -> &Token {
        self.tokens.get(self.pos).unwrap_or(&Token::Eof)
    }

    fn advance(&mut self) -> Token {
        let tok = self.tokens.get(self.pos).cloned().unwrap_or(Token::Eof);
        if self.pos < self.tokens.len() {
            self.pos += 1;
        }
        tok
    }

    fn expect(&mut self, expected: Token) {
        let tok = self.advance();
        if tok != expected {
            panic!("Ожидался {:?}, получен {:?}", expected, tok);
        }
    }

    fn parse_type(&mut self) -> TypeAnnot {
        match self.advance() {
            Token::TypeNumbers => TypeAnnot::Numbers,
            Token::TypeWords => TypeAnnot::Words,
            Token::TypeSherlock => TypeAnnot::Sherlock,
            Token::TypeCollections => TypeAnnot::Collections,
            Token::TypeNottype => TypeAnnot::Nottype,
            t => panic!("Ожидался тип, получен {:?}", t),
        }
    }

    // Парсит программу (набор инструкций до EOF)
    fn parse_program(&mut self) -> Vec<Stmt> {
        let mut stmts = Vec::new();
        while self.peek() != &Token::Eof {
            stmts.push(self.parse_stmt());
        }
        stmts
    }

    fn parse_stmt(&mut self) -> Stmt {
        match self.peek() {
            Token::If | Token::When | Token::Why => {
                let is_why = if self.peek() == &Token::Why {
                    self.advance();
                    true
                } else {
                    // when или if
                    self.advance();
                    false
                };

                let cond = self.parse_expr();
                self.expect(Token::LBrace);
                let then_branch = self.parse_block();
                self.expect(Token::RBrace);

                let else_branch = if self.peek() == &Token::Else {
                    self.advance();
                    self.expect(Token::LBrace);
                    let b = self.parse_block();
                    self.expect(Token::RBrace);
                    Some(b)
                } else {
                    None
                };

                // Точка с запятой после if/when/why необязательна, но если есть — съедим
                if self.peek() == &Token::Semicolon {
                    self.advance();
                }

                Stmt::If { cond, then_branch, else_branch, is_why }
            }

            Token::For => {
                self.advance();
                let var = match self.advance() {
                    Token::Ident(s) => s.to_lowercase(),
                    t => panic!("Ожидался идентификатор, получен {:?}", t),
                };
                self.expect(Token::In);

                // Теперь парсим выражение (обычно collections(...))
                let iterable = self.parse_expr();

                self.expect(Token::LBrace);
                let body = self.parse_block();
                self.expect(Token::RBrace);

                if self.peek() == &Token::Semicolon {
                    self.advance();
                }

                Stmt::For { var, iterable, body }
            }

            Token::TypeNumbers | Token::TypeWords | Token::TypeSherlock
            | Token::TypeCollections | Token::TypeNottype => {
                // Объявление переменной: numbers n = 5;
                let ty = self.parse_type();
                let name = match self.advance() {
                    Token::Ident(s) => s.to_lowercase(),
                    t => panic!("Ожидался идентификатор, получен {:?}", t),
                };
                self.expect(Token::Assign);
                let value = self.parse_expr();
                self.expect(Token::Semicolon);
                Stmt::Let { name, ty, value }
            }

            Token::Ident(_) => {
                // Может быть присваиванием или выражением
                let name = match self.advance() {
                    Token::Ident(s) => s.to_lowercase(),
                    _ => unreachable!(),
                };

                if self.peek() == &Token::Assign {
                    self.advance();
                    let value = self.parse_expr();
                    self.expect(Token::Semicolon);
                    Stmt::Assign { name, value }
                } else {
                    // Это было выражение, но мы уже съели идентификатор.
                    // Нужно восстановить: создадим Variable и продолжим как выражение.
                    // Проще: вернуть выражение с учётом уже прочитанного имени.
                    // Но у нас parse_expr начнёт заново. Поэтому сделаем хак:
                    // откатим позицию назад и вызовем parse_expr.
                    self.pos -= 1;
                    let expr = self.parse_expr();
                    self.expect(Token::Semicolon);
                    Stmt::Expr(expr)
                }
            }

            _ => {
                // Просто выражение (например, вызов функции)
                let expr = self.parse_expr();
                self.expect(Token::Semicolon);
                Stmt::Expr(expr)
            }
        }
    }

    fn parse_block(&mut self) -> Vec<Stmt> {
        let mut stmts = Vec::new();
        while self.peek() != &Token::RBrace && self.peek() != &Token::Eof {
            stmts.push(self.parse_stmt());
        }
        stmts
    }

    // Разбор выражений с приоритетами (упрощённый рекурсивный спуск)
    fn parse_expr(&mut self) -> Expr {
        self.parse_or()
    }

    fn parse_or(&mut self) -> Expr {
        let mut left = self.parse_and();
        while self.peek() == &Token::Or {
            self.advance();
            let right = self.parse_and();
            left = Expr::Binary(Box::new(left), BinOp::Or, Box::new(right));
        }
        left
    }

    fn parse_and(&mut self) -> Expr {
        let mut left = self.parse_eq();
        while self.peek() == &Token::And {
            self.advance();
            let right = self.parse_eq();
            left = Expr::Binary(Box::new(left), BinOp::And, Box::new(right));
        }
        left
    }

    fn parse_eq(&mut self) -> Expr {
        let mut left = self.parse_cmp();
        loop {
            match self.peek() {
                Token::Eq => {
                    self.advance();
                    let right = self.parse_cmp();
                    left = Expr::Binary(Box::new(left), BinOp::Eq, Box::new(right));
                }
                Token::Neq => {
                    self.advance();
                    let right = self.parse_cmp();
                    left = Expr::Binary(Box::new(left), BinOp::Neq, Box::new(right));
                }
                _ => break,
            }
        }
        left
    }

    fn parse_cmp(&mut self) -> Expr {
        let mut left = self.parse_add();
        loop {
            match self.peek() {
                Token::Lt => {
                    self.advance();
                    let right = self.parse_add();
                    left = Expr::Binary(Box::new(left), BinOp::Lt, Box::new(right));
                }
                Token::Gt => {
                    self.advance();
                    let right = self.parse_add();
                    left = Expr::Binary(Box::new(left), BinOp::Gt, Box::new(right));
                }
                Token::Le => {
                    self.advance();
                    let right = self.parse_add();
                    left = Expr::Binary(Box::new(left), BinOp::Le, Box::new(right));
                }
                Token::Ge => {
                    self.advance();
                    let right = self.parse_add();
                    left = Expr::Binary(Box::new(left), BinOp::Ge, Box::new(right));
                }
                _ => break,
            }
        }
        left
    }

    fn parse_add(&mut self) -> Expr {
        let mut left = self.parse_mul();
        loop {
            match self.peek() {
                Token::Plus => {
                    self.advance();
                    let right = self.parse_mul();
                    left = Expr::Binary(Box::new(left), BinOp::Add, Box::new(right));
                }
                Token::Minus => {
                    self.advance();
                    let right = self.parse_mul();
                    left = Expr::Binary(Box::new(left), BinOp::Sub, Box::new(right));
                }
                _ => break,
            }
        }
        left
    }

    fn parse_mul(&mut self) -> Expr {
        let mut left = self.parse_unary();
        loop {
            match self.peek() {
                Token::Star => {
                    self.advance();
                    let right = self.parse_unary();
                    left = Expr::Binary(Box::new(left), BinOp::Mul, Box::new(right));
                }
                Token::Slash => {
                    self.advance();
                    let right = self.parse_unary();
                    left = Expr::Binary(Box::new(left), BinOp::Div, Box::new(right));
                }
                _ => break,
            }
        }
        left
    }

    fn parse_unary(&mut self) -> Expr {
        match self.peek() {
            Token::Not => {
                self.advance();
                let expr = self.parse_unary();
                Expr::Unary(UnOp::Not, Box::new(expr))
            }
            Token::Minus => {
                self.advance();
                let expr = self.parse_unary();
                Expr::Unary(UnOp::Neg, Box::new(expr))
            }
            _ => self.parse_primary(),
        }
    }

    fn parse_primary(&mut self) -> Expr {
        match self.advance() {
            Token::Number(n) => Expr::Number(n),
            Token::Float(f) => Expr::Float(f),
            Token::Text(s) => Expr::Text(s),
            Token::True => Expr::Bool(true),
            Token::False => Expr::Bool(false),
            Token::None => Expr::None,
            Token::Ident(name) => {
                let lower = name.to_lowercase();
                // Проверяем, не вызов ли это функции (например, collections(...))
                if self.peek() == &Token::LParen {
                    self.advance(); // съедаем '('
                    let mut args = Vec::new();
                    if self.peek() != &Token::RParen {
                        loop {
                            args.push(self.parse_expr());
                            if self.peek() == &Token::Comma {
                                self.advance();
                            } else {
                                break;
                            }
                        }
                    }
                    self.expect(Token::RParen);
                    Expr::Call(lower, args)
                } else {
                    Expr::Variable(lower)
                }
            }
            Token::LParen => {
                let expr = self.parse_expr();
                self.expect(Token::RParen);
                expr
            }
            t => panic!("Неожиданный токен в выражении: {:?}", t),
        }
    }
}

// ============================================================
// 4. ЗНАЧЕНИЯ И СРЕДА ВЫПОЛНЕНИЯ
// ============================================================

#[derive(Debug, Clone)]
enum Value {
    Number(i64),
    Float(f64),
    Text(String),
    Bool(bool),
    None,
    List(Vec<Value>),
}

impl Value {
    fn type_name(&self) -> &'static str {
        match self {
            Value::Number(_) | Value::Float(_) => "numbers",
            Value::Text(_) => "words",
            Value::Bool(_) => "sherlock",
            Value::List(_) => "collections",
            Value::None => "nottype",
        }
    }

    fn as_bool(&self) -> bool {
        match self {
            Value::Bool(b) => *b,
            _ => panic!("Ожидалось логическое значение (sherlock), получено {}", self.type_name()),
        }
    }

    fn as_number(&self) -> f64 {
        match self {
            Value::Number(n) => *n as f64,
            Value::Float(f) => *f,
            _ => panic!("Ожидалось число (numbers), получено {}", self.type_name()),
        }
    }
}

struct Interpreter {
    // Среда: имя переменной (в нижнем регистре) -> значение
    env: HashMap<String, Value>,
    // Для проверки типов при объявлении
    var_types: HashMap<String, TypeAnnot>,
}

impl Interpreter {
    fn new() -> Self {
        Interpreter {
            env: HashMap::new(),
            var_types: HashMap::new(),
        }
    }

    fn execute_block(&mut self, stmts: &[Stmt]) {
        for stmt in stmts {
            self.execute_stmt(stmt);
        }
    }

    fn execute_stmt(&mut self, stmt: &Stmt) {
        match stmt {
            Stmt::Let { name, ty, value } => {
                let val = self.eval_expr(value);
                // Проверка типов
                let expected_type = match ty {
                    TypeAnnot::Numbers => vec!["numbers"],
                    TypeAnnot::Words => vec!["words"],
                    TypeAnnot::Sherlock => vec!["sherlock"],
                    TypeAnnot::Collections => vec!["collections"],
                    TypeAnnot::Nottype => vec!["nottype"],
                };
                if !expected_type.contains(&val.type_name()) {
                    panic!(
                        "Ошибка типа: переменная '{}' объявлена как {:?}, но значение имеет тип {}",
                        name, ty, val.type_name()
                    );
                }
                self.env.insert(name.clone(), val);
                self.var_types.insert(name.clone(), *ty);
            }

            Stmt::Assign { name, value } => {
                if !self.env.contains_key(name) {
                    panic!("Переменная '{}' не объявлена", name);
                }
                let val = self.eval_expr(value);
                // Проверка типа при присваивании
                if let Some(ty) = self.var_types.get(name) {
                    let expected = match ty {
                        TypeAnnot::Numbers => vec!["numbers"],
                        TypeAnnot::Words => vec!["words"],
                        TypeAnnot::Sherlock => vec!["sherlock"],
                        TypeAnnot::Collections => vec!["collections"],
                        TypeAnnot::Nottype => vec!["nottype"],
                    };
                    if !expected.contains(&val.type_name()) {
                        panic!(
                            "Ошибка типа при присваивании '{}': ожидался {:?}, получен {}",
                            name, ty, val.type_name()
                        );
                    }
                }
                self.env.insert(name.clone(), val);
            }

            Stmt::Expr(expr) => {
                let val = self.eval_expr(expr);
                // Если это не None и не Bool(false) (чтобы не спамить), можно вывести?
                // Для простоты выводим только если это не None.
                if !matches!(val, Value::None) {
                    // Но чтобы не было спама в циклах, может, лучше не выводить?
                    // В учебном языке пусть выражения-инструкции просто вычисляются.
                    // Вывод сделаем только через why.
                }
            }

            Stmt::If { cond, then_branch, else_branch, is_why } => {
                let cond_val = self.eval_expr(cond);
                let cond_bool = cond_val.as_bool();

                if *is_why {
                    // Специальная конструкция why: печатает значение условия и выполняет ветку
                    println!("why -> {}", cond_bool);
                }

                if cond_bool {
                    self.execute_block(then_branch);
                } else if let Some(else_b) = else_branch {
                    self.execute_block(else_b);
                }
            }

            Stmt::For { var, iterable, body } => {
                let iter_val = self.eval_expr(iterable);
                let items = match iter_val {
                    Value::List(list) => list,
                    other => panic!("Для цикла for требуется collections, получено {}", other.type_name()),
                };

                for item in items {
                    // Сохраняем старое значение переменной, если было, чтобы восстановить после цикла
                    let old_val = self.env.get(var).cloned();
                    self.env.insert(var.clone(), item);
                    self.execute_block(body);
                    // Восстанавливаем (или удаляем, если не было)
                    if let Some(old) = old_val {
                        self.env.insert(var.clone(), old);
                    } else {
                        self.env.remove(var);
                    }
                }
            }
        }
    }

    fn eval_expr(&mut self, expr: &Expr) -> Value {
        match expr {
            Expr::Number(n) => Value::Number(*n),
            Expr::Float(f) => Value::Float(*f),
            Expr::Text(s) => Value::Text(s.clone()),
            Expr::Bool(b) => Value::Bool(*b),
            Expr::None => Value::None,

            Expr::Variable(name) => {
                self.env
                    .get(name)
                    .cloned()
                    .unwrap_or_else(|| panic!("Неизвестная переменная: {}", name))
            }

            Expr::Binary(left, op, right) => {
                // Для and/or нужна ленивая семантика? В учебном языке можно и без неё,
                // но для корректности сделаем короткое замыкание.
                if matches!(op, BinOp::And) {
                    let l = self.eval_expr(left);
                    if !l.as_bool() {
                        return Value::Bool(false);
                    }
                    let r = self.eval_expr(right);
                    return Value::Bool(r.as_bool());
                }
                if matches!(op, BinOp::Or) {
                    let l = self.eval_expr(left);
                    if l.as_bool() {
                        return Value::Bool(true);
                    }
                    let r = self.eval_expr(right);
                    return Value::Bool(r.as_bool());
                }

                let l = self.eval_expr(left);
                let r = self.eval_expr(right);

                match op {
                    BinOp::Add => match (&l, &r) {
                        (Value::Number(a), Value::Number(b)) => Value::Number(a + b),
                        (Value::Float(a), Value::Float(b)) => Value::Float(a + b),
                        (Value::Number(a), Value::Float(b)) => Value::Float(*a as f64 + b),
                        (Value::Float(a), Value::Number(b)) => Value::Float(a + *b as f64),
                        (Value::Text(a), Value::Text(b)) => Value::Text(format!("{}{}", a, b)),
                        _ => panic!("Нельзя сложить {} и {}", l.type_name(), r.type_name()),
                    },
                    BinOp::Sub => {
                        let a = l.as_number();
                        let b = r.as_number();
                        if matches!(l, Value::Float(_)) || matches!(r, Value::Float(_)) {
                            Value::Float(a - b)
                        } else {
                            Value::Number(a as i64 - b as i64)
                        }
                    }
                    BinOp::Mul => {
                        let a = l.as_number();
                        let b = r.as_number();
                        if matches!(l, Value::Float(_)) || matches!(r, Value::Float(_)) {
                            Value::Float(a * b)
                        } else {
                            Value::Number(a as i64 * b as i64)
                        }
                    }
                    BinOp::Div => {
                        let a = l.as_number();
                        let b = r.as_number();
                        if b == 0.0 {
                            panic!("Деление на ноль");
                        }
                        if matches!(l, Value::Float(_)) || matches!(r, Value::Float(_)) {
                            Value::Float(a / b)
                        } else {
                            Value::Number(a as i64 / b as i64)
                        }
                    }
                    BinOp::Eq => Value::Bool(values_equal(&l, &r)),
                    BinOp::Neq => Value::Bool(!values_equal(&l, &r)),
                    BinOp::Lt => Value::Bool(l.as_number() < r.as_number()),
                    BinOp::Gt => Value::Bool(l.as_number() > r.as_number()),
                    BinOp::Le => Value::Bool(l.as_number() <= r.as_number()),
                    BinOp::Ge => Value::Bool(l.as_number() >= r.as_number()),
                    BinOp::And | BinOp::Or => unreachable!(),
                }
            }

            Expr::Unary(op, expr) => {
                let val = self.eval_expr(expr);
                match op {
                    UnOp::Not => Value::Bool(!val.as_bool()),
                    UnOp::Neg => match val {
                        Value::Number(n) => Value::Number(-n),
                        Value::Float(f) => Value::Float(-f),
                        _ => panic!("Унарный минус применим только к numbers"),
                    },
                }
            }

            Expr::Call(name, args) => {
                // Наша новая функция print!
                if name == "print" {
                    let mut output = String::new();
                    for (i, arg) in args.iter().enumerate() {
                        let val = self.eval_expr(arg);
                        // Превращаем значение в строку для вывода
                        let val_str = match val {
                            Value::Number(n) => n.to_string(),
                            Value::Float(f) => f.to_string(),
                            Value::Text(s) => s, // Строки выводим без кавычек
                            Value::Bool(b) => b.to_string(),
                            Value::None => "none".to_string(),
                            Value::List(l) => format!("{:?}", l), // Вывод списка
                        };
                        
                        // Если аргументов несколько, разделяем их пробелом
                        if i > 0 { output.push(' '); }
                        output.push_str(&val_str);
                    }
                    println!("{}", output);
                    return Value::None;
                }

                // Встроенная функция для циклов
                if name == "collections" {
                    if args.len() != 2 {
                        panic!("collections() ожидает 2 аргумента: начало и конец (не включая конец)");
                    }
                    let start = self.eval_expr(&args[0]).as_number() as i64;
                    let end = self.eval_expr(&args[1]).as_number() as i64;
                    let list: Vec<Value> = (start..end).map(Value::Number).collect();
                    Value::List(list)
                } else {
                    panic!("Неизвестная функция: {}", name);
                }
            }
        }
    }
}

fn values_equal(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => x == y,
        (Value::Float(x), Value::Float(y)) => x == y,
        (Value::Number(x), Value::Float(y)) => (*x as f64) == *y,
        (Value::Float(x), Value::Number(y)) => *x == (*y as f64),
        (Value::Text(x), Value::Text(y)) => x == y,
        (Value::Bool(x), Value::Bool(y)) => x == y,
        (Value::None, Value::None) => true,
        (Value::List(x), Value::List(y)) => {
            x.len() == y.len() && x.iter().zip(y.iter()).all(|(a, b)| values_equal(a, b))
        }
        _ => false,
    }
}

// ============================================================
// 5. ЗАПУСК
// ============================================================

fn run_source(source: &str) {
    let lexer = Lexer::new(source);
    let tokens = lexer.tokenize();
    let mut parser = Parser::new(tokens);
    let program = parser.parse_program();

    let mut interpreter = Interpreter::new();
    interpreter.execute_block(&program);
}

fn main() {
    println!("TOP! Language Interpreter v0.1");
    println!("Введите код (пустая строка для выхода):");

    loop {
        print!("> ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();

        if input.trim().is_empty() {
            break;
        }

        // Простейшая обработка ошибок: перехватываем панику
        let result = std::panic::catch_unwind(|| {
            run_source(&input);
        });

        if result.is_err() {
            eprintln!("[Ошибка выполнения]");
        }
    }
}