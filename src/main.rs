use std::{cell::RefCell, env, fs, process, rc::Rc};

#[derive(Clone, Debug, PartialEq)]
enum Token {
    Id(String), Num(i64), Str(String), Lp, Rp, Lb, Rb, Comma, Semi, Dot,
    Eq, Plus, Minus, Star, Slash, Fn, Class, Let, Return, Print, New, True, False, Eof,
}
fn lex(source: &str) -> Result<Vec<Token>, String> {
    let chars: Vec<char> = source.chars().collect();
    let (mut i, mut out) = (0, Vec::new());
    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() { i += 1; continue; }
        if c == '/' && chars.get(i + 1) == Some(&'/') {
            while i < chars.len() && chars[i] != '\n' { i += 1; }
            continue;
        }
        if c.is_ascii_digit() {
            let start = i;
            while i < chars.len() && chars[i].is_ascii_digit() { i += 1; }
            let raw: String = chars[start..i].iter().collect();
            out.push(Token::Num(raw.parse().map_err(|_| format!("Entier hors limites : {raw}"))?));
            continue;
        }
        if c == '"' {
            i += 1;
            let mut value = String::new();
            let mut closed = false;
            while i < chars.len() {
                match chars[i] {
                    '"' => { i += 1; closed = true; break; }
                    '\\' => {
                        i += 1;
                        let escaped = *chars.get(i).ok_or("Échappement incomplet dans une chaîne")?;
                        value.push(match escaped { 'n' => '\n', 'r' => '\r', 't' => '\t', '"' => '"', '\\' => '\\', other => return Err(format!("Échappement inconnu : \\{other}")) });
                        i += 1;
                    }
                    ch => { value.push(ch); i += 1; }
                }
            }
            if !closed { return Err("Chaîne non terminée".into()); }
            out.push(Token::Str(value));
            continue;
        }
        if c.is_alphabetic() || c == '_' {
            let start = i;
            while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '_') { i += 1; }
            let word: String = chars[start..i].iter().collect();
            out.push(match word.as_str() {
                "fn" => Token::Fn, "class" => Token::Class, "let" => Token::Let,
                "return" => Token::Return, "print" => Token::Print, "new" => Token::New,
                "true" => Token::True, "false" => Token::False, _ => Token::Id(word),
            });
            continue;
        }
        out.push(match c {
            '(' => Token::Lp, ')' => Token::Rp, '{' => Token::Lb, '}' => Token::Rb,
            ',' => Token::Comma, ';' => Token::Semi, '.' => Token::Dot, '=' => Token::Eq,
            '+' => Token::Plus, '-' => Token::Minus, '*' => Token::Star, '/' => Token::Slash,
            _ => return Err(format!("Caractère inconnu « {c} »")),
        });
        i += 1;
    }
    out.push(Token::Eof);
    Ok(out)
}

#[derive(Clone, Debug)]
enum Expr {
    Value(Value), Variable(String), Binary(Box<Expr>, Token, Box<Expr>),
    Call(Box<Expr>, Vec<Expr>), Member(Box<Expr>, String), New(String, Vec<Expr>),
}
#[derive(Clone, Debug)]
enum Stmt {
    Let(String, Expr), Assign(Expr, Expr), Print(Expr), Expression(Expr),
    Return(Expr), Class(String, Vec<Method>),
}
#[derive(Clone, Debug)]
struct Method { name: String, parameters: Vec<String>, body: Vec<Stmt> }
#[derive(Clone, Debug)]
enum Value { Integer(i64), Text(String), Boolean(bool), Object(Rc<RefCell<Object>>), Nil }
#[derive(Debug)]
struct Object { class_name: String, fields: Vec<(String, Value)> }
impl std::fmt::Display for Value {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Integer(n) => write!(f, "{n}"), Self::Text(s) => write!(f, "{s}"),
            Self::Boolean(b) => write!(f, "{b}"), Self::Object(o) => write!(f, "instance de {}", o.borrow().class_name),
            Self::Nil => write!(f, "vide"),
        }
    }
}

struct Parser { tokens: Vec<Token>, position: usize }
impl Parser {
    fn peek(&self) -> &Token { &self.tokens[self.position] }
    fn take(&mut self) -> Token { let token = self.tokens[self.position].clone(); self.position += 1; token }
    fn expect(&mut self, expected: Token) -> Result<(), String> {
        if *self.peek() == expected { self.take(); Ok(()) }
        else { Err(format!("Attendu {expected:?}, reçu {:?}", self.peek())) }
    }
    fn identifier(&mut self) -> Result<String, String> {
        match self.take() { Token::Id(name) => Ok(name), other => Err(format!("Identifiant attendu, reçu {other:?}")) }
    }
    fn parameters(&mut self) -> Result<Vec<String>, String> {
        self.expect(Token::Lp)?;
        let mut parameters = Vec::new();
        if *self.peek() != Token::Rp {
            loop {
                parameters.push(self.identifier()?);
                if *self.peek() != Token::Comma { break; }
                self.take();
            }
        }
        self.expect(Token::Rp)?;
        Ok(parameters)
    }
    fn block(&mut self) -> Result<Vec<Stmt>, String> {
        self.expect(Token::Lb)?;
        let mut body = Vec::new();
        while *self.peek() != Token::Rb && *self.peek() != Token::Eof { body.push(self.statement()?); }
        self.expect(Token::Rb)?;
        Ok(body)
    }
    fn program(&mut self) -> Result<Vec<Stmt>, String> {
        let mut body = Vec::new();
        while *self.peek() != Token::Eof { body.push(self.statement()?); }
        Ok(body)
    }
    fn statement(&mut self) -> Result<Stmt, String> {
        match self.take() {
            Token::Let => {
                let name = self.identifier()?; self.expect(Token::Eq)?;
                let value = self.expression()?; self.expect(Token::Semi)?;
                Ok(Stmt::Let(name, value))
            }
            Token::Print => { let value = self.expression()?; self.expect(Token::Semi)?; Ok(Stmt::Print(value)) }
            Token::Return => { let value = self.expression()?; self.expect(Token::Semi)?; Ok(Stmt::Return(value)) }
            Token::Class => {
                let name = self.identifier()?; self.expect(Token::Lb)?;
                let mut methods = Vec::new();
                while *self.peek() != Token::Rb && *self.peek() != Token::Eof {
                    self.expect(Token::Fn)?;
                    let method_name = self.identifier()?;
                    let parameters = self.parameters()?;
                    methods.push(Method { name: method_name, parameters, body: self.block()? });
                }
                self.expect(Token::Rb)?;
                Ok(Stmt::Class(name, methods))
            }
            Token::Id(name) => {
                if *self.peek() == Token::Eq {
                    self.take(); let value = self.expression()?; self.expect(Token::Semi)?;
                    Ok(Stmt::Assign(Expr::Variable(name), value))
                } else {
                    self.position -= 1;
                    let target = self.expression()?;
                    if *self.peek() == Token::Eq {
                        self.take(); let value = self.expression()?; self.expect(Token::Semi)?;
                        Ok(Stmt::Assign(target, value))
                    } else {
                        self.expect(Token::Semi)?; Ok(Stmt::Expression(target))
                    }
                }
            }
            other => Err(format!("Instruction inattendue : {other:?}")),
        }
    }
    fn expression(&mut self) -> Result<Expr, String> { self.addition() }
    fn addition(&mut self) -> Result<Expr, String> {
        let mut left = self.multiplication()?;
        while *self.peek() == Token::Plus || *self.peek() == Token::Minus {
            let op = self.take(); left = Expr::Binary(Box::new(left), op, Box::new(self.multiplication()?));
        }
        Ok(left)
    }
    fn multiplication(&mut self) -> Result<Expr, String> {
        let mut left = self.postfix()?;
        while *self.peek() == Token::Star || *self.peek() == Token::Slash {
            let op = self.take(); left = Expr::Binary(Box::new(left), op, Box::new(self.postfix()?));
        }
        Ok(left)
    }
    fn postfix(&mut self) -> Result<Expr, String> {
        let mut value = self.atom()?;
        loop {
            match self.peek() {
                Token::Dot => { self.take(); value = Expr::Member(Box::new(value), self.identifier()?); }
                Token::Lp => {
                    self.take(); let mut args = Vec::new();
                    if *self.peek() != Token::Rp {
                        loop { args.push(self.expression()?); if *self.peek() != Token::Comma { break; } self.take(); }
                    }
                    self.expect(Token::Rp)?; value = Expr::Call(Box::new(value), args);
                }
                _ => break,
            }
        }
        Ok(value)
    }
    fn atom(&mut self) -> Result<Expr, String> {
        Ok(match self.take() {
            Token::Num(n) => Expr::Value(Value::Integer(n)),
            Token::Str(s) => Expr::Value(Value::Text(s)),
            Token::True => Expr::Value(Value::Boolean(true)),
            Token::False => Expr::Value(Value::Boolean(false)),
            Token::Id(name) => Expr::Variable(name),
            Token::New => { let name = self.identifier()?; let args = self.arguments()?; Expr::New(name, args) }
            Token::Lp => { let value = self.expression()?; self.expect(Token::Rp)?; value }
            other => return Err(format!("Expression inattendue : {other:?}")),
        })
    }
    fn arguments(&mut self) -> Result<Vec<Expr>, String> {
        self.expect(Token::Lp)?; let mut args = Vec::new();
        if *self.peek() != Token::Rp {
            loop { args.push(self.expression()?); if *self.peek() != Token::Comma { break; } self.take(); }
        }
        self.expect(Token::Rp)?; Ok(args)
    }
}

struct Vm { variables: Vec<(String, Value)>, classes: Vec<(String, Vec<Method>)> }
impl Vm {
    fn get(&self, name: &str) -> Result<Value, String> {
        self.variables.iter().rev().find(|(key, _)| key == name).map(|(_, value)| value.clone())
            .ok_or_else(|| format!("Variable inconnue : {name}"))
    }
    fn set(&mut self, name: &str, value: Value) -> Result<(), String> {
        let slot = self.variables.iter_mut().rev().find(|(key, _)| key == name)
            .ok_or_else(|| format!("Variable inconnue : {name}"))?;
        slot.1 = value; Ok(())
    }
    fn evaluate(&mut self, expression: &Expr) -> Result<Value, String> {
        match expression {
            Expr::Value(value) => Ok(value.clone()),
            Expr::Variable(name) => self.get(name),
            Expr::Binary(left, op, right) => {
                let a = self.evaluate(left)?; let b = self.evaluate(right)?;
                match (a, b, op) {
                    (Value::Integer(a), Value::Integer(b), Token::Plus) => a.checked_add(b).map(Value::Integer).ok_or("Débordement entier".into()),
                    (Value::Integer(a), Value::Integer(b), Token::Minus) => a.checked_sub(b).map(Value::Integer).ok_or("Débordement entier".into()),
                    (Value::Integer(a), Value::Integer(b), Token::Star) => a.checked_mul(b).map(Value::Integer).ok_or("Débordement entier".into()),
                    (Value::Integer(_), Value::Integer(0), Token::Slash) => Err("Division par zéro".into()),
                    (Value::Integer(a), Value::Integer(b), Token::Slash) => a.checked_div(b).map(Value::Integer).ok_or("Débordement entier".into()),
                    (Value::Text(a), Value::Text(b), Token::Plus) => Ok(Value::Text(a + &b)),
                    _ => Err("Types incompatibles pour l’opération".into()),
                }
            }
            Expr::Member(receiver, name) => {
                let object = self.evaluate(receiver)?;
                match object {
                    Value::Object(object) => object.borrow().fields.iter().rev().find(|(key, _)| key == name)
                        .map(|(_, value)| value.clone()).ok_or_else(|| format!("Attribut inconnu : {name}")),
                    _ => Err("Accès à un attribut sur une valeur qui n’est pas un objet".into()),
                }
            }
            Expr::New(class_name, args) => {
                let methods = self.classes.iter().find(|(name, _)| name == class_name)
                    .map(|(_, methods)| methods.clone()).ok_or_else(|| format!("Classe inconnue : {class_name}"))?;
                let object = Value::Object(Rc::new(RefCell::new(Object { class_name: class_name.clone(), fields: Vec::new() })));
                if let Some(initializer) = methods.iter().find(|method| method.name == "init") {
                    self.invoke_method(object.clone(), initializer.clone(), args)?;
                } else if !args.is_empty() { return Err(format!("Le constructeur de {class_name} n’accepte aucun argument")); }
                Ok(object)
            }
            Expr::Call(callee, args) => {
                if let Expr::Variable(name) = callee.as_ref() {
                    let values = args.iter().map(|arg| self.evaluate(arg)).collect::<Result<Vec<_>, _>>()?;
                    if name == "texte" {
                        if values.len() != 1 { return Err("texte attend exactement un argument".into()); }
                        return Ok(Value::Text(values[0].to_string()));
                    }
                    if name == "annoncer" || name == "print" {
                        if values.len() != 1 { return Err(format!("{name} attend exactement un argument")); }
                        println!("{}", values[0]); return Ok(Value::Nil);
                    }
                    return Err(format!("Fonction inconnue : {name}"));
                }
                if let Expr::Member(receiver, method_name) = callee.as_ref() {
                    let object = self.evaluate(receiver)?;
                    let class_name = match &object {
                        Value::Object(instance) => instance.borrow().class_name.clone(),
                        _ => return Err("Appel de méthode sur une valeur qui n’est pas un objet".into()),
                    };
                    let method = self.classes.iter().find(|(name, _)| name == &class_name)
                        .and_then(|(_, methods)| methods.iter().find(|method| method.name == *method_name))
                        .cloned().ok_or_else(|| format!("Méthode inconnue : {class_name}.{method_name}"))?;
                    return self.invoke_method(object, method, args);
                }
                Err("Cette cible ne peut pas être appelée".into())
            }
        }
    }
    fn invoke_method(&mut self, object: Value, method: Method, args: &[Expr]) -> Result<Value, String> {
        if args.len() != method.parameters.len() {
            return Err(format!("{} attend {} argument(s), reçu {}", method.name, method.parameters.len(), args.len()));
        }
        let values = args.iter().map(|arg| self.evaluate(arg)).collect::<Result<Vec<_>, _>>()?;
        let saved = self.variables.len();
        self.variables.push(("self".into(), object));
        for (name, value) in method.parameters.iter().zip(values) { self.variables.push((name.clone(), value)); }
        let result = self.execute(&method.body);
        self.variables.truncate(saved);
        Ok(result?.unwrap_or(Value::Nil))
    }
    fn execute(&mut self, statements: &[Stmt]) -> Result<Option<Value>, String> {
        for statement in statements {
            match statement {
                Stmt::Let(name, expression) => {
                    if self.variables.iter().any(|(key, _)| key == name) { return Err(format!("Variable déjà déclarée : {name}")); }
                    let value = self.evaluate(expression)?; self.variables.push((name.clone(), value));
                }
                Stmt::Assign(target, expression) => {
                    let value = self.evaluate(expression)?;
                    match target {
                        Expr::Variable(name) => self.set(name, value)?,
                        Expr::Member(receiver, name) => match self.evaluate(receiver)? {
                            Value::Object(object) => {
                                let mut object = object.borrow_mut();
                                if let Some((_, slot)) = object.fields.iter_mut().rev().find(|(key, _)| key == name) { *slot = value; }
                                else { object.fields.push((name.clone(), value)); }
                            }
                            _ => return Err("Affectation d’attribut sur une valeur qui n’est pas un objet".into()),
                        },
                        _ => return Err("Cible d’affectation invalide".into()),
                    }
                }
                Stmt::Print(expression) => println!("{}", self.evaluate(expression)?),
                Stmt::Expression(expression) => { self.evaluate(expression)?; }
                Stmt::Return(expression) => return Ok(Some(self.evaluate(expression)?)),
                Stmt::Class(name, methods) => {
                    if self.classes.iter().any(|(key, _)| key == name) { return Err(format!("Classe déjà déclarée : {name}")); }
                    self.classes.push((name.clone(), methods.clone()));
                }
            }
        }
        Ok(None)
    }
}
fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() == 2 && args[1] == "--version" { println!("Sabri 0.2.0"); return; }
    if args.len() != 2 {
        eprintln!("Sabri 0.2.0 — langage accessible\nUsage : sabri <fichier.sabri> | sabri --version");
        return;
    }
    let source = match fs::read_to_string(&args[1]) {
        Ok(source) => source,
        Err(error) => { eprintln!("Erreur Sabri : lecture impossible : {error}"); process::exit(2); }
    };
    let result = lex(&source).and_then(|tokens| Parser { tokens, position: 0 }.program())
        .and_then(|program| Vm { variables: Vec::new(), classes: Vec::new() }.execute(&program).map(|_| ()));
    if let Err(error) = result { eprintln!("Erreur Sabri : {error}"); process::exit(1); }
}


#[cfg(test)]
mod tests {
    use super::*;

    fn run(source: &str) -> Result<Vm, String> {
        let tokens = lex(source)?;
        let program = Parser { tokens, position: 0 }.program()?;
        let mut vm = Vm { variables: Vec::new(), classes: Vec::new() };
        vm.execute(&program)?;
        Ok(vm)
    }

    #[test]
    fn arithmetic_and_text_are_evaluated() {
        let vm = run("let total = 6 * 7; let message = \"Sab\" + \"ri\";").unwrap();
        assert!(matches!(vm.get("total"), Ok(Value::Integer(42))));
        assert!(matches!(vm.get("message"), Ok(Value::Text(value)) if value == "Sabri"));
    }

    #[test]
    fn object_constructor_fields_and_methods_work() {
        let vm = run(r#"
            class Personne {
                fn init(nom) { self.nom = nom; }
                fn saluer() { return "Bonjour " + self.nom; }
            }
            let p = new Personne("Sabri");
            let message = p.saluer();
            p.nom = "Sabri accessible";
        "#).unwrap();
        assert!(matches!(vm.get("message"), Ok(Value::Text(value)) if value == "Bonjour Sabri"));
        let object = vm.get("p").unwrap();
        if let Value::Object(object) = object {
            assert!(matches!(object.borrow().fields.iter().find(|(name, _)| name == "nom"), Some((_, Value::Text(value))) if value == "Sabri accessible"));
        } else {
            panic!("p doit être un objet");
        }
    }

    #[test]
    fn division_by_zero_is_reported() {
        let result = run("let valeur = 10 / 0;");
        assert!(matches!(result, Err(message) if message == "Division par zéro"));
    }

    #[test]
    fn unknown_class_is_reported() {
        let result = run("let objet = new Absente();");
        assert!(matches!(result, Err(message) if message == "Classe inconnue : Absente"));
    }

    #[test]
    fn unterminated_string_is_reported() {
        assert!(matches!(lex("print \"incomplet;"), Err(message) if message == "Chaîne non terminée"));
    }
}
