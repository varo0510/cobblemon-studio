//! MoLang: las fórmulas de las animaciones y las partículas. El texto se convierte en un árbol y se calcula; jamás se ejecuta.
//! Los ángulos van en grados. Lo que no se entiende vale 0, como en la app de siempre.

#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Num(f64),
    /// Una variable, con el número que le haya dado quien compila.
    Var(u16),
    Menos(Box<Expr>),
    No(Box<Expr>),
    Bin(Op, Box<Expr>, Box<Expr>),
    Si(Box<Expr>, Box<Expr>, Box<Expr>),
    Fun(Fun, Vec<Expr>),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Op {
    O,
    Y,
    Igual,
    Distinto,
    Menor,
    MenorIgual,
    Mayor,
    MayorIgual,
    Mas,
    Menos,
    Por,
    Entre,
    Resto,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Fun {
    Sin,
    Cos,
    Abs,
    Sqrt,
    Pow,
    Exp,
    Ln,
    Floor,
    Round,
    Ceil,
    Trunc,
    Mod,
    Clamp,
    Lerp,
    Min,
    Max,
    Atan2,
    Primero,
    Cero,
    Azar,
    Asen,
    Acos,
    Atan,
    Signo,
    ConSigno,
    Hermite,
    GiraHacia,
    AGrados,
    ARadianes,
}

/// Las animaciones y las partículas no conocen las mismas funciones; `random` en una animación no es azar (parpadearía).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Tabla {
    Animacion,
    Particulas,
}

/// De dónde salen las variables al calcular.
pub trait Entorno {
    fn var(&mut self, id: u16) -> f64;
    /// Un número de 0 a 1.
    fn azar(&mut self) -> f64 {
        0.0
    }
}

const FICHAS: usize = 4000;
const HONDO: usize = 400;

#[derive(Debug, Clone, PartialEq)]
enum Ficha {
    Num(f64),
    Id(String),
    Op(&'static str),
}

const OPS: [&str; 20] = ["||", "&&", "==", "!=", "<=", ">=", "-", "+", "*", "/", "%", "<", ">", "!", "?", ":", "(", ")", ",", ";"];
const NIVELES: [&[(&str, Op)]; 6] = [
    &[("||", Op::O)],
    &[("&&", Op::Y)],
    &[("==", Op::Igual), ("!=", Op::Distinto)],
    &[("<", Op::Menor), ("<=", Op::MenorIgual), (">", Op::Mayor), (">=", Op::MayorIgual)],
    &[("+", Op::Mas), ("-", Op::Menos)],
    &[("*", Op::Por), ("/", Op::Entre), ("%", Op::Resto)],
];

fn fichas(s: &str) -> Option<Vec<Ficha>> {
    let (b, mut i, mut out) = (s.as_bytes(), 0, Vec::new());
    let cifra = |i: usize| b.get(i).is_some_and(u8::is_ascii_digit);
    while i < b.len() {
        if b[i].is_ascii_whitespace() {
            i += 1;
            continue;
        }
        if out.len() >= FICHAS {
            return None;
        }
        let a = i;
        if cifra(i) || (b[i] == b'.' && cifra(i + 1)) {
            while cifra(i) {
                i += 1;
            }
            if b.get(i) == Some(&b'.') {
                i += 1;
                while cifra(i) {
                    i += 1;
                }
            }
            if b.get(i) == Some(&b'e') {
                let j = i + 1 + matches!(b.get(i + 1), Some(b'+' | b'-')) as usize;
                if cifra(j) {
                    i = j;
                    while cifra(i) {
                        i += 1;
                    }
                }
            }
            out.push(Ficha::Num(s[a..i].parse().ok()?));
        } else if b[i].is_ascii_lowercase() || b[i] == b'_' {
            let letra = |i: usize| b.get(i).is_some_and(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == b'_');
            while letra(i) {
                i += 1;
            }
            while b.get(i) == Some(&b'.') && letra(i + 1) {
                i += 1;
                while letra(i) {
                    i += 1;
                }
            }
            out.push(Ficha::Id(s[a..i].to_string()));
        } else if b[i] == b'\'' {
            // (un texto solo sirve para compararlo con otro: un número que sale de él)
            let fin = i + 1 + s[i + 1..].find('\'')?;
            let n = s[i + 1..fin].bytes().fold(7u32, |h, c| h.wrapping_mul(31).wrapping_add(c as u32));
            out.push(Ficha::Num(1e6 + n as f64));
            i = fin + 1;
        } else {
            let op = OPS.iter().find(|o| s.as_bytes()[i..].starts_with(o.as_bytes()))?;
            i += op.len();
            out.push(Ficha::Op(op));
        }
    }
    Some(out)
}

struct Lector<'a> {
    f: Vec<Ficha>,
    i: usize,
    hondo: usize,
    tabla: Tabla,
    vars: &'a dyn Fn(&str, &str) -> Option<u16>,
}

impl Lector<'_> {
    fn come(&mut self, op: &str) -> bool {
        let es = matches!(self.f.get(self.i), Some(Ficha::Op(o)) if *o == op);
        self.i += es as usize;
        es
    }
    fn pide(&mut self, op: &str) -> Option<()> {
        self.come(op).then_some(())
    }
    fn ternario(&mut self) -> Option<Expr> {
        let a = self.binario(0)?;
        if !self.come("?") {
            return Some(a);
        }
        let b = self.ternario()?;
        let c = if self.come(":") { self.ternario()? } else { Expr::Num(0.0) };
        Some(Expr::Si(a.into(), b.into(), c.into()))
    }
    fn binario(&mut self, n: usize) -> Option<Expr> {
        if n == NIVELES.len() {
            return self.unario();
        }
        let mut a = self.binario(n + 1)?;
        while let Some(Ficha::Op(o)) = self.f.get(self.i) {
            let Some((_, op)) = NIVELES[n].iter().find(|x| x.0 == *o) else { break };
            self.i += 1;
            a = Expr::Bin(*op, a.into(), self.binario(n + 1)?.into());
        }
        Some(a)
    }
    fn unario(&mut self) -> Option<Expr> {
        self.hondo += 1;
        if self.hondo > HONDO {
            return None;
        }
        let e = if self.come("-") {
            Expr::Menos(self.unario()?.into())
        } else if self.come("+") {
            self.unario()?
        } else if self.come("!") {
            Expr::No(self.unario()?.into())
        } else {
            self.atomo()?
        };
        self.hondo -= 1;
        Some(e)
    }
    fn atomo(&mut self) -> Option<Expr> {
        let x = self.f.get(self.i)?.clone();
        self.i += 1;
        match x {
            Ficha::Num(n) => Some(Expr::Num(n)),
            Ficha::Op("(") => {
                let e = self.ternario()?;
                self.pide(")")?;
                Some(e)
            }
            Ficha::Op(_) => None,
            Ficha::Id(id) => {
                // (como en el juego, un nombre suelto o desconocido vale 0 él solo, no la fórmula entera)
                let (pre, nom) = id.split_once('.').unwrap_or(("", &id));
                let mut args = None;
                if self.come("(") {
                    let mut v = Vec::new();
                    if !self.come(")") {
                        loop {
                            v.push(self.ternario()?);
                            if !self.come(",") {
                                break;
                            }
                        }
                        self.pide(")")?;
                    }
                    args = Some(v);
                }
                if pre == "math" {
                    if nom == "pi" {
                        return Some(Expr::Num(std::f64::consts::PI));
                    }
                    return Some(funcion(nom, self.tabla).zip(args).map_or(Expr::Num(0.0), |(f, a)| Expr::Fun(f, a)));
                }
                let pre = match pre {
                    "query" | "q" => "query",
                    "variable" | "v" => "variable",
                    "temp" | "t" => "temp",
                    "context" | "c" => "context",
                    _ => return Some(Expr::Num(0.0)),
                };
                Some(if args.is_none() { (self.vars)(pre, nom).map_or(Expr::Num(0.0), Expr::Var) } else { Expr::Num(0.0) })
            }
        }
    }
}

fn funcion(nom: &str, t: Tabla) -> Option<Fun> {
    let solo_anim = t == Tabla::Animacion;
    Some(match nom {
        "sin" => Fun::Sin,
        "cos" => Fun::Cos,
        "abs" => Fun::Abs,
        "sqrt" => Fun::Sqrt,
        "pow" => Fun::Pow,
        "exp" => Fun::Exp,
        "floor" => Fun::Floor,
        "round" => Fun::Round,
        "ceil" => Fun::Ceil,
        "mod" => Fun::Mod,
        "clamp" => Fun::Clamp,
        "lerp" => Fun::Lerp,
        "min" => Fun::Min,
        "max" => Fun::Max,
        "ln" => Fun::Ln,
        "trunc" => Fun::Trunc,
        "atan2" => Fun::Atan2,
        "asin" => Fun::Asen,
        "acos" => Fun::Acos,
        "atan" => Fun::Atan,
        "sign" => Fun::Signo,
        "copy_sign" => Fun::ConSigno,
        "hermite_blend" => Fun::Hermite,
        "lerp_rotate" | "lerprotate" => Fun::GiraHacia,
        "r2d" => Fun::AGrados,
        "d2r" => Fun::ARadianes,
        "die_roll" | "die_roll_integer" => Fun::Cero,
        "random" | "random_integer" => {
            if solo_anim {
                Fun::Primero
            } else {
                Fun::Azar
            }
        }
        _ => return None,
    })
}

/// Texto → árbol, o nada si no se entiende. `vars(prefijo, nombre)` da el número de cada variable; las desconocidas valen 0.
pub fn compila(texto: &str, tabla: Tabla, vars: &dyn Fn(&str, &str) -> Option<u16>) -> Option<Expr> {
    let s = texto.to_lowercase();
    let mut l = Lector { f: fichas(&s)?, i: 0, hondo: 0, tabla, vars };
    let e = l.ternario()?;
    // (lo que sobre detrás no cuenta: `…*4,46` es `…*4`)
    Some(e)
}

fn verdad(x: f64) -> bool {
    x != 0.0 && !x.is_nan()
}
fn menor(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() { f64::NAN } else { a.min(b) }
}
fn mayor(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() { f64::NAN } else { a.max(b) }
}

impl Expr {
    fn cruda(&self, en: &mut dyn Entorno) -> f64 {
        let si = |b: bool| b as u8 as f64;
        match self {
            Expr::Num(n) => *n,
            Expr::Var(v) => en.var(*v),
            Expr::Menos(e) => -e.cruda(en),
            Expr::No(e) => si(!verdad(e.cruda(en))),
            Expr::Si(a, b, c) => {
                if verdad(a.cruda(en)) {
                    b.cruda(en)
                } else {
                    c.cruda(en)
                }
            }
            Expr::Bin(Op::O, a, b) => si(verdad(a.cruda(en)) || verdad(b.cruda(en))),
            Expr::Bin(Op::Y, a, b) => si(verdad(a.cruda(en)) && verdad(b.cruda(en))),
            Expr::Bin(op, a, b) => {
                let (a, b) = (a.cruda(en), b.cruda(en));
                match op {
                    Op::Igual => si(a == b),
                    Op::Distinto => si(a != b),
                    Op::Menor => si(a < b),
                    Op::MenorIgual => si(a <= b),
                    Op::Mayor => si(a > b),
                    Op::MayorIgual => si(a >= b),
                    Op::Mas => a + b,
                    Op::Menos => a - b,
                    Op::Por => a * b,
                    Op::Entre => a / b,
                    _ => a % b,
                }
            }
            Expr::Fun(f, args) => {
                let v: Vec<f64> = args.iter().map(|e| e.cruda(en)).collect();
                let a = |i: usize| v.get(i).copied().unwrap_or(f64::NAN);
                let o = |x: f64, d: f64| if verdad(x) { x } else { d };
                match f {
                    Fun::Sin => a(0).to_radians().sin(),
                    Fun::Cos => a(0).to_radians().cos(),
                    Fun::Abs => a(0).abs(),
                    Fun::Sqrt => a(0).sqrt(),
                    Fun::Exp => a(0).exp(),
                    Fun::Ln => a(0).ln(),
                    Fun::Pow => {
                        if a(1).is_nan() {
                            f64::NAN
                        } else {
                            a(0).powf(a(1))
                        }
                    }
                    Fun::Floor => a(0).floor(),
                    Fun::Ceil => a(0).ceil(),
                    Fun::Trunc => a(0).trunc(),
                    Fun::Round => (a(0) + 0.5).floor(),
                    Fun::Mod => a(0) % a(1),
                    Fun::Asen => a(0).asin().to_degrees(),
                    Fun::Acos => a(0).acos().to_degrees(),
                    Fun::Atan => a(0).atan().to_degrees(),
                    Fun::Signo => {
                        if a(0) == 0.0 {
                            0.0
                        } else {
                            a(0).signum()
                        }
                    }
                    Fun::ConSigno => a(0).copysign(a(1)),
                    Fun::Hermite => a(0) * a(0) * (3.0 - 2.0 * a(0)),
                    Fun::GiraHacia => a(0) + ((a(1) - a(0) + 540.0).rem_euclid(360.0) - 180.0) * a(2),
                    Fun::AGrados => a(0).to_degrees(),
                    Fun::ARadianes => a(0).to_radians(),
                    Fun::Clamp => menor(a(2), mayor(a(1), a(0))),
                    Fun::Lerp => a(0) + (a(1) - a(0)) * a(2),
                    Fun::Min => v.iter().copied().fold(f64::INFINITY, menor),
                    Fun::Max => v.iter().copied().fold(f64::NEG_INFINITY, mayor),
                    Fun::Atan2 => a(0).atan2(a(1)).to_degrees(),
                    Fun::Primero => o(a(0), 0.0),
                    Fun::Cero => 0.0,
                    Fun::Azar => {
                        let d = o(a(0), 0.0);
                        d + en.azar() * (o(a(1), 1.0) - d)
                    }
                }
            }
        }
    }
    /// El valor; lo que no sea un número normal (dividir por cero…) es 0.
    pub fn valor(&self, en: &mut dyn Entorno) -> f64 {
        let x = self.cruda(en);
        if x.is_finite() { x } else { 0.0 }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    struct T(f64);
    impl Entorno for T {
        fn var(&mut self, id: u16) -> f64 {
            if id == 0 { self.0 } else { self.0 * 20.0 }
        }
    }
    fn v(s: &str) -> Option<f64> {
        compila(s, Tabla::Animacion, &|p, n| (p == "query" && n == "anim_time").then_some(0)).map(|e| e.valor(&mut T(0.5)))
    }
    #[test]
    fn cuentas() {
        for (s, r) in [
            ("1+2*3", 7.0),
            ("(1+2)*3", 9.0),
            ("-2*-3", 6.0),
            ("math.sin(90)", 1.0),
            ("q.anim_time*2", 1.0),
            ("1 ? 2 : 3", 2.0),
            ("0 ? 2", 0.0),
            ("2>1&&!0", 1.0),
            ("7%4", 3.0),
            ("math.mod(-1,4)", -1.0),
            ("math.atan(1)", 45.0),
            ("math.copy_sign(3,-1)", -3.0),
            ("math.lerp_rotate(350,10,0.5)", 360.0),
            ("2+math.nada(1)", 2.0),
            ("-12.5+math.sin(90*sf-90)*10", -22.5),
            ("2*4,46", 8.0),
            ("hola", 0.0),
            ("'aire'=='AIRE'", 1.0),
            ("q.estilo=='aire' ? 1 : 2", 2.0),
            ("math.clamp(9,0,5)", 5.0),
            ("math.min(3,1,2)", 1.0),
            ("1/0", 0.0),
            ("v.rara+1", 1.0),
            ("1.5e1;", 15.0),
            ("MATH.PI", std::f64::consts::PI),
            (".5+1.", 1.5),
            ("math.round(-0.5)", 0.0),
            ("math.pow(2)", 0.0),
        ] {
            assert!((v(s).unwrap() - r).abs() < 1e-12, "{s} = {:?}, no {r}", v(s));
        }
    }
    #[test]
    fn lo_que_no_se_entiende() {
        for s in ["", "1+", "(1", "ñ"] {
            assert_eq!(v(s), None, "{s}");
        }
        assert_eq!(v(&"(".repeat(5000)), None);
        assert_eq!(v(&("-".repeat(3000) + "1")), None);
    }
}
