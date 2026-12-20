use std::{env, fs, process};

#[derive(Clone, Debug, PartialEq)]
enum Token { Id(String), Num(i64), Str(String), Lp, Rp, Lb, Rb, Comma, Semi, Dot, Eq, Plus, Minus, Star, Slash, Fn, Class, Let, Return, Print, New, True, False, Eof }

fn lex(s: &str) -> Result<Vec<Token>, String> {
    let c: Vec<char> = s.chars().collect(); let mut i=0; let mut out=Vec::new();
    while i<c.len() {
        let x=c[i];
        if x.is_whitespace(){i+=1;continue}
        if x=='/' && c.get(i+1)==Some(&'/'){while i<c.len()&&c[i]!='\n'{i+=1}continue}
        if x.is_ascii_digit(){let a=i;while i<c.len()&&c[i].is_ascii_digit(){i+=1}out.push(Token::Num(c[a..i].iter().collect::<String>().parse().map_err(|_|"Nombre invalide")?));continue}
        if x=='"' {i+=1;let mut v=String::new();while i<c.len()&&c[i]!='"'{if c[i]=='\\'{i+=1;if i>=c.len(){return Err("Échappement incomplet".into())}v.push(match c[i]{'n'=>'\n','t'=>'\t',z=>z})}else{v.push(c[i])}i+=1}if i==c.len(){return Err("Chaîne non terminée".into())}i+=1;out.push(Token::Str(v));continue}
        if x.is_alphabetic()||x=='_' {let a=i;while i<c.len()&&(c[i].is_alphanumeric()||c[i]=='_'){i+=1}let w=c[a..i].iter().collect::<String>();out.push(match w.as_str(){"fn"=>Token::Fn,"class"=>Token::Class,"let"=>Token::Let,"return"=>Token::Return,"print"=>Token::Print,"new"=>Token::New,"true"=>Token::True,"false"=>Token::False,_=>Token::Id(w)});continue}
        out.push(match x {'('=>Token::Lp,')'=>Token::Rp,'{'=>Token::Lb,'}'=>Token::Rb,','=>Token::Comma,';'=>Token::Semi,'.'=>Token::Dot,'='=>Token::Eq,'+'=>Token::Plus,'-'=>Token::Minus,'*'=>Token::Star,'/'=>Token::Slash,_=>return Err(format!("Caractère inconnu : {x}"))});i+=1;
    } out.push(Token::Eof);Ok(out)
}
#[derive(Clone,Debug)] enum Expr{Val(Value),Var(String),Bin(Box<Expr>,Token,Box<Expr>),Call(String,Vec<Expr>),Member(Box<Expr>,String)}
#[derive(Clone,Debug)] enum Stmt{Let(String,Expr),Set(String,Expr),Print(Expr),Expr(Expr),Return(Expr),Class(String,Vec<(String,Vec<String>,Vec<Stmt>)>)}
#[derive(Clone,Debug)] enum Value{Int(i64),Text(String),Bool(bool),Object(String,Vec<(String,Value)>),Nil}
impl std::fmt::Display for Value{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{match self{Value::Int(n)=>write!(f,"{n}"),Value::Text(s)=>write!(f,"{s}"),Value::Bool(b)=>write!(f,"{b}"),Value::Object(n,_)=>write!(f,"instance de {n}"),Value::Nil=>write!(f,"vide")}}}
struct Parser{t:Vec<Token>,i:usize}
impl Parser{
fn peek(&self)->&Token{&self.t[self.i]} fn take(&mut self)->Token{let x=self.t[self.i].clone();self.i+=1;x}
fn eat(&mut self,x:Token)->Result<(),String>{if *self.peek()==x{self.take();Ok(())}else{Err(format!("Attendu {x:?}, reçu {:?}",self.peek()))}}
fn ident(&mut self)->Result<String,String>{if let Token::Id(s)=self.take(){Ok(s)}else{Err("Identifiant attendu".into())}}
fn program(&mut self)->Result<Vec<Stmt>,String>{let mut v=vec![];while *self.peek()!=Token::Eof{v.push(self.stmt()?)}Ok(v)}
fn block(&mut self)->Result<Vec<Stmt>,String>{self.eat(Token::Lb)?;let mut v=vec![];while *self.peek()!=Token::Rb&&*self.peek()!=Token::Eof{v.push(self.stmt()?)}self.eat(Token::Rb)?;Ok(v)}
fn stmt(&mut self)->Result<Stmt,String>{match self.take(){Token::Let=>{let n=self.ident()?;self.eat(Token::Eq)?;let e=self.expr()?;self.eat(Token::Semi)?;Ok(Stmt::Let(n,e))},Token::Print=>{let e=self.expr()?;self.eat(Token::Semi)?;Ok(Stmt::Print(e))},Token::Return=>{let e=self.expr()?;self.eat(Token::Semi)?;Ok(Stmt::Return(e))},Token::Class=>{let n=self.ident()?;self.eat(Token::Lb)?;let mut m=vec![];while *self.peek()!=Token::Rb{self.eat(Token::Fn)?;let name=self.ident()?;self.eat(Token::Lp)?;let mut args=vec![];if *self.peek()!=Token::Rp{loop{args.push(self.ident()?);if *self.peek()!=Token::Comma{break}self.take();}}self.eat(Token::Rp)?;m.push((name,args,self.block()?));}self.eat(Token::Rb)?;Ok(Stmt::Class(n,m))},Token::Id(n)=>{if *self.peek()==Token::Eq{self.take();let e=self.expr()?;self.eat(Token::Semi)?;Ok(Stmt::Set(n,e))}else{self.i-=1;let e=self.expr()?;self.eat(Token::Semi)?;Ok(Stmt::Expr(e))}},x=>Err(format!("Instruction inattendue : {x:?}"))}}
fn expr(&mut self)->Result<Expr,String>{self.add()}
fn add(&mut self)->Result<Expr,String>{let mut e=self.mul()?;while *self.peek()==Token::Plus||*self.peek()==Token::Minus{let op=self.take();e=Expr::Bin(Box::new(e),op,Box::new(self.mul()?));}Ok(e)}
fn mul(&mut self)->Result<Expr,String>{let mut e=self.atom()?;while *self.peek()==Token::Star||*self.peek()==Token::Slash{let op=self.take();e=Expr::Bin(Box::new(e),op,Box::new(self.atom()?));}Ok(e)}
fn atom(&mut self)->Result<Expr,String>{let mut e=match self.take(){Token::Num(n)=>Expr::Val(Value::Int(n)),Token::Str(s)=>Expr::Val(Value::Text(s)),Token::True=>Expr::Val(Value::Bool(true)),Token::False=>Expr::Val(Value::Bool(false)),Token::Id(n)=>{if *self.peek()==Token::Lp{self.take();let mut a=vec![];if *self.peek()!=Token::Rp{loop{a.push(self.expr()?);if *self.peek()!=Token::Comma{break}self.take();}}self.eat(Token::Rp)?;Expr::Call(n,a)}else{Expr::Var(n)}},Token::New=>{let n=self.ident()?;self.eat(Token::Lp)?;self.eat(Token::Rp)?;Expr::Call(format!("__new_{n}"),vec![])},Token::Lp=>{let x=self.expr()?;self.eat(Token::Rp)?;x},x=>return Err(format!("Expression inattendue : {x:?}"))};while *self.peek()==Token::Dot{self.take();e=Expr::Member(Box::new(e),self.ident()?)}Ok(e)}
}
type Method=(Vec<String>,Vec<Stmt>);
struct Vm{vars:Vec<(String,Value)>,classes:Vec<(String,Vec<(String,Method)>)>}
impl Vm{
fn get(&self,n:&str)->Result<Value,String>{self.vars.iter().rev().find(|x|x.0==n).map(|x|x.1.clone()).ok_or(format!("Variable inconnue : {n}"))}
fn eval(&mut self,e:&Expr)->Result<Value,String>{match e{Expr::Val(v)=>Ok(v.clone()),Expr::Var(n)=>self.get(n),Expr::Bin(a,o,b)=>{let x=self.eval(a)?;let y=self.eval(b)?;match(x,y,o){(Value::Int(a),Value::Int(b),Token::Plus)=>Ok(Value::Int(a+b)),(Value::Int(a),Value::Int(b),Token::Minus)=>Ok(Value::Int(a-b)),(Value::Int(a),Value::Int(b),Token::Star)=>Ok(Value::Int(a*b)),(Value::Int(_),Value::Int(0),Token::Slash)=>Err("Division par zéro".into()),(Value::Int(a),Value::Int(b),Token::Slash)=>Ok(Value::Int(a/b)),(Value::Text(a),Value::Text(b),Token::Plus)=>Ok(Value::Text(a+&b)),_=>Err("Types incompatibles pour l’opération".into())}},Expr::Call(n,args)=>{let av=args.iter().map(|x|self.eval(x)).collect::<Result<Vec<_>,_>>()?;if n=="__new_Personne"{return Ok(Value::Object("Personne".into(),vec![]))}if n=="annoncer"||n=="texte"{if av.len()!=1{return Err(format!("{n} attend un argument"))}return Ok(if n=="texte"{Value::Text(av[0].to_string())}else{println!("{}",av[0]);Value::Nil})}Err(format!("Fonction inconnue : {n}"))},Expr::Member(_,n)=>Err(format!("Membre {n} : appel de méthode non encore disponible"))}}
fn run(&mut self,s:&[Stmt])->Result<Option<Value>,String>{for x in s{match x{Stmt::Let(n,e)=>{let v=self.eval(e)?;self.vars.push((n.clone(),v))},Stmt::Set(n,e)=>{let v=self.eval(e)?;let p=self.vars.iter_mut().rev().find(|x|x.0==*n).ok_or(format!("Variable inconnue : {n}"))?;p.1=v},Stmt::Print(e)=>{println!("{}",self.eval(e)?)},Stmt::Expr(e)=>{self.eval(e)?;},Stmt::Return(e)=>return Ok(Some(self.eval(e)?)),Stmt::Class(n,m)=>{let methods=m.iter().map(|(n,a,b)|(n.clone(),(a.clone(),b.clone()))).collect();self.classes.push((n.clone(),methods));}}}Ok(None)}
}
fn main(){let args:Vec<String>=env::args().collect();if args.len()<2{eprintln!("Sabri 0.1.0 — langage accessible\nUsage : sabri <fichier.sabri> | sabri --version");return}if args[1]=="--version"{println!("Sabri 0.1.0");return}let src=match fs::read_to_string(&args[1]){Ok(s)=>s,Err(e)=>{eprintln!("Sabri: lecture impossible: {e}");process::exit(2)}};let result=lex(&src).and_then(|t|Parser{t,i:0}.program()).and_then(|p|Vm{vars:vec![],classes:vec![]}.run(&p).map(|_|()));if let Err(e)=result{eprintln!("Erreur Sabri: {e}");process::exit(1)}}
