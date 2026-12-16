//! JSON mínimo (parser + serializador) só com a biblioteca padrão.
use std::collections::BTreeMap;
use std::fmt::Write as _;

#[derive(Debug, Clone, PartialEq)]
pub enum Valor {
    Nulo,
    Bool(bool),
    Numero(f64),
    Texto(String),
    Lista(Vec<Valor>),
    Objeto(BTreeMap<String, Valor>),
}

impl Valor {
    pub fn get(&self, chave: &str) -> Option<&Valor> {
        match self {
            Valor::Objeto(m) => m.get(chave),
            _ => None,
        }
    }
    pub fn texto(&self) -> Option<&str> {
        match self {
            Valor::Texto(s) => Some(s),
            _ => None,
        }
    }
    pub fn numero(&self) -> Option<f64> {
        match self {
            Valor::Numero(n) => Some(*n),
            _ => None,
        }
    }
    pub fn lista(&self) -> Option<&Vec<Valor>> {
        match self {
            Valor::Lista(l) => Some(l),
            _ => None,
        }
    }
    pub fn objeto(pares: Vec<(&str, Valor)>) -> Valor {
        Valor::Objeto(pares.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
    }
    pub fn textos(itens: &[String]) -> Valor {
        Valor::Lista(itens.iter().map(|s| Valor::Texto(s.clone())).collect())
    }
    pub fn para_json(&self) -> String {
        let mut s = String::new();
        self.escrever(&mut s, 0, false);
        s
    }
    pub fn para_json_bonito(&self) -> String {
        let mut s = String::new();
        self.escrever(&mut s, 0, true);
        s
    }
    fn escrever(&self, s: &mut String, nivel: usize, bonito: bool) {
        match self {
            Valor::Nulo => s.push_str("null"),
            Valor::Bool(b) => s.push_str(if *b { "true" } else { "false" }),
            Valor::Numero(n) => {
                if n.fract() == 0.0 && n.abs() < 1e15 {
                    let _ = write!(s, "{}", *n as i64);
                } else {
                    let _ = write!(s, "{n}");
                }
            }
            Valor::Texto(t) => escapar(s, t),
            Valor::Lista(l) => {
                if l.is_empty() {
                    s.push_str("[]");
                    return;
                }
                s.push('[');
                for (i, item) in l.iter().enumerate() {
                    if i > 0 {
                        s.push(',');
                    }
                    if bonito {
                        s.push('\n');
                        s.push_str(&"  ".repeat(nivel + 1));
                    }
                    item.escrever(s, nivel + 1, bonito);
                }
                if bonito {
                    s.push('\n');
                    s.push_str(&"  ".repeat(nivel));
                }
                s.push(']');
            }
            Valor::Objeto(m) => {
                if m.is_empty() {
                    s.push_str("{}");
                    return;
                }
                s.push('{');
                for (i, (k, v)) in m.iter().enumerate() {
                    if i > 0 {
                        s.push(',');
                    }
                    if bonito {
                        s.push('\n');
                        s.push_str(&"  ".repeat(nivel + 1));
                    }
                    escapar(s, k);
                    s.push(':');
                    if bonito {
                        s.push(' ');
                    }
                    v.escrever(s, nivel + 1, bonito);
                }
                if bonito {
                    s.push('\n');
                    s.push_str(&"  ".repeat(nivel));
                }
                s.push('}');
            }
        }
    }
}

fn escapar(s: &mut String, t: &str) {
    s.push('"');
    for c in t.chars() {
        match c {
            '"' => s.push_str("\\\""),
            '\\' => s.push_str("\\\\"),
            '\n' => s.push_str("\\n"),
            '\r' => s.push_str("\\r"),
            '\t' => s.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let _ = write!(s, "\\u{:04x}", c as u32);
            }
            c => s.push(c),
        }
    }
    s.push('"');
}

pub fn analisar(texto: &str) -> Result<Valor, String> {
    let bytes: Vec<char> = texto.chars().collect();
    let mut p = Parser { chars: &bytes, pos: 0 };
    p.espacos();
    let v = p.valor()?;
    p.espacos();
    if p.pos != bytes.len() {
        return Err("conteúdo extra depois do JSON".to_string());
    }
    Ok(v)
}

struct Parser<'a> {
    chars: &'a [char],
    pos: usize,
}

impl Parser<'_> {
    fn espacos(&mut self) {
        while self.pos < self.chars.len() && self.chars[self.pos].is_whitespace() {
            self.pos += 1;
        }
    }
    fn atual(&self) -> Result<char, String> {
        self.chars.get(self.pos).copied().ok_or_else(|| "fim inesperado do JSON".to_string())
    }
    fn valor(&mut self) -> Result<Valor, String> {
        self.espacos();
        match self.atual()? {
            '{' => self.objeto(),
            '[' => self.lista(),
            '"' => Ok(Valor::Texto(self.texto()?)),
            't' => self.literal("true", Valor::Bool(true)),
            'f' => self.literal("false", Valor::Bool(false)),
            'n' => self.literal("null", Valor::Nulo),
            _ => self.numero(),
        }
    }
    fn literal(&mut self, esperado: &str, valor: Valor) -> Result<Valor, String> {
        for c in esperado.chars() {
            if self.atual()? != c {
                return Err(format!("literal inválido, esperado {esperado}"));
            }
            self.pos += 1;
        }
        Ok(valor)
    }
    fn objeto(&mut self) -> Result<Valor, String> {
        self.pos += 1;
        let mut mapa = BTreeMap::new();
        self.espacos();
        if self.atual()? == '}' {
            self.pos += 1;
            return Ok(Valor::Objeto(mapa));
        }
        loop {
            self.espacos();
            let chave = self.texto()?;
            self.espacos();
            if self.atual()? != ':' {
                return Err("esperado ':' em objeto".to_string());
            }
            self.pos += 1;
            let v = self.valor()?;
            mapa.insert(chave, v);
            self.espacos();
            match self.atual()? {
                ',' => self.pos += 1,
                '}' => {
                    self.pos += 1;
                    return Ok(Valor::Objeto(mapa));
                }
                _ => return Err("esperado ',' ou '}' em objeto".to_string()),
            }
        }
    }
    fn lista(&mut self) -> Result<Valor, String> {
        self.pos += 1;
        let mut itens = Vec::new();
        self.espacos();
        if self.atual()? == ']' {
            self.pos += 1;
            return Ok(Valor::Lista(itens));
        }
        loop {
            itens.push(self.valor()?);
            self.espacos();
            match self.atual()? {
                ',' => self.pos += 1,
                ']' => {
                    self.pos += 1;
                    return Ok(Valor::Lista(itens));
                }
                _ => return Err("esperado ',' ou ']' em lista".to_string()),
            }
        }
    }
    fn texto(&mut self) -> Result<String, String> {
        if self.atual()? != '"' {
            return Err("esperado texto entre aspas".to_string());
        }
        self.pos += 1;
        let mut s = String::new();
        loop {
            let c = self.atual()?;
            self.pos += 1;
            match c {
                '"' => return Ok(s),
                '\\' => {
                    let e = self.atual()?;
                    self.pos += 1;
                    match e {
                        '"' => s.push('"'),
                        '\\' => s.push('\\'),
                        '/' => s.push('/'),
                        'n' => s.push('\n'),
                        'r' => s.push('\r'),
                        't' => s.push('\t'),
                        'b' => s.push('\u{0008}'),
                        'f' => s.push('\u{000c}'),
                        'u' => {
                            let mut codigo = 0u32;
                            for _ in 0..4 {
                                let h = self.atual()?;
                                self.pos += 1;
                                codigo = codigo * 16
                                    + h.to_digit(16).ok_or("escape \\u inválido")?;
                            }
                            s.push(char::from_u32(codigo).unwrap_or('\u{fffd}'));
                        }
                        _ => return Err("escape inválido em texto".to_string()),
                    }
                }
                c => s.push(c),
            }
        }
    }
    fn numero(&mut self) -> Result<Valor, String> {
        let inicio = self.pos;
        while self.pos < self.chars.len()
            && matches!(self.chars[self.pos], '-' | '+' | '.' | 'e' | 'E' | '0'..='9')
        {
            self.pos += 1;
        }
        let trecho: String = self.chars[inicio..self.pos].iter().collect();
        trecho.parse::<f64>().map(Valor::Numero)
            .map_err(|_| format!("número inválido: {trecho}"))
    }
}
