//! Núcleo do ARA 274 — Diáspora Conectada.
//!
//! Organiza os vínculos de quem vive fora do país: janelas de ligação
//! com a terra natal respeitando os fusos, rituais com data (aniversário
//! da mãe, festa junina da comunidade, chamada de domingo…) ordenados
//! pelo que vem primeiro, e vínculos entre membros da mesma origem.
//! Tudo local e determinístico; nenhum contato externo é feito.
use crate::json::Valor;
use std::collections::BTreeMap;

pub const VERSAO: &str = "1.0.0";
pub const PORTA: u16 = 2740;
pub const DATA_REFERENCIA: (i32, u32, u32) = (2026, 12, 16);

#[derive(Debug, Clone)]
pub struct Ritual {
    pub nome: String,
    pub mes: u32,
    pub dia: u32,
}

#[derive(Debug, Clone)]
pub struct Membro {
    pub nome: String,
    pub pais_atual: String,
    pub cidade_atual: String,
    pub origem: String,
    pub fuso: f64,
    pub interesses: Vec<String>,
    pub rituais: Vec<Ritual>,
    pub nota: String,
}

pub fn mascarar(texto: &str) -> String {
    let mut saida = String::new();
    let mut resto = texto;
    loop {
        let minusculo = resto.to_lowercase();
        let achado = ["token", "senha", "password", "secret", "api_key", "bearer"]
            .iter()
            .filter_map(|p| minusculo.find(p).map(|i| (i, p.len())))
            .min_by_key(|(i, _)| *i);
        match achado {
            None => {
                saida.push_str(resto);
                return saida;
            }
            Some((i, len)) => {
                saida.push_str(&resto[..i + len]);
                saida.push_str("=••••");
                let depois = &resto[i + len..];
                let depois = depois.trim_start_matches([' ', ':', '=']);
                let fim = depois.find(char::is_whitespace).unwrap_or(depois.len());
                resto = &depois[fim..];
            }
        }
    }
}

fn lista_textos(v: Option<&Valor>, campo: &str, nome: &str) -> Result<Vec<String>, String> {
    match v {
        None => Ok(Vec::new()),
        Some(Valor::Lista(itens)) => {
            let mut saida = Vec::new();
            for item in itens {
                match item.texto() {
                    Some(t) if !t.trim().is_empty() => {
                        saida.push(t.trim().to_lowercase())
                    }
                    _ => return Err(format!("{nome}: campo '{campo}' deve ser lista de textos")),
                }
            }
            Ok(saida)
        }
        Some(_) => Err(format!("{nome}: campo '{campo}' deve ser lista de textos")),
    }
}

pub fn validar_membros(dados: &Valor) -> Result<(Vec<Membro>, f64), String> {
    let lista = dados.get("membros").and_then(|v| v.lista())
        .ok_or("informe uma lista 'membros' com pelo menos 1 pessoa")?;
    if lista.is_empty() {
        return Err("informe uma lista 'membros' com pelo menos 1 pessoa".to_string());
    }
    let fuso_origem = dados.get("fuso_origem").and_then(|v| v.numero()).unwrap_or(-3.0);
    if !(-12.0..=14.0).contains(&fuso_origem) {
        return Err("'fuso_origem' deve estar entre -12 e 14".to_string());
    }
    let mut membros = Vec::new();
    let mut nomes = Vec::new();
    for (i, m) in lista.iter().enumerate() {
        let nome = m.get("nome").and_then(|v| v.texto()).unwrap_or("").trim().to_string();
        let pais = m.get("pais_atual").and_then(|v| v.texto()).unwrap_or("").trim().to_string();
        if nome.is_empty() || pais.is_empty() {
            return Err(format!("membro {}: 'nome' e 'pais_atual' são obrigatórios", i + 1));
        }
        if nomes.contains(&nome.to_lowercase()) {
            return Err(format!("nome repetido: {nome}"));
        }
        nomes.push(nome.to_lowercase());
        let fuso = m.get("fuso").and_then(|v| v.numero()).unwrap_or(0.0);
        if !(-12.0..=14.0).contains(&fuso) {
            return Err(format!("{nome}: 'fuso' deve estar entre -12 e 14"));
        }
        let mut rituais = Vec::new();
        if let Some(itens) = m.get("rituais").and_then(|v| v.lista()) {
            for r in itens {
                let rnome = r.get("nome").and_then(|v| v.texto()).unwrap_or("").trim().to_string();
                let mes = r.get("mes").and_then(|v| v.numero()).unwrap_or(0.0) as u32;
                let dia = r.get("dia").and_then(|v| v.numero()).unwrap_or(0.0) as u32;
                if rnome.is_empty() || !(1..=12).contains(&mes) || !(1..=31).contains(&dia) {
                    return Err(format!("{nome}: ritual precisa de nome, mes 1-12 e dia 1-31"));
                }
                rituais.push(Ritual { nome: rnome, mes, dia });
            }
        }
        membros.push(Membro {
            nome: nome.clone(),
            pais_atual: pais,
            cidade_atual: m.get("cidade_atual").and_then(|v| v.texto()).unwrap_or("").trim().to_string(),
            origem: m.get("origem").and_then(|v| v.texto()).unwrap_or("Brasil").trim().to_string(),
            fuso,
            interesses: lista_textos(m.get("interesses"), "interesses", &nome)?,
            rituais,
            nota: mascarar(m.get("nota").and_then(|v| v.texto()).unwrap_or("")),
        });
    }
    Ok((membros, fuso_origem))
}

fn dias_no_mes(ano: i32, mes: u32) -> u32 {
    match mes {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        _ => if (ano % 4 == 0 && ano % 100 != 0) || ano % 400 == 0 { 29 } else { 28 },
    }
}

/// Dias desde uma época fixa (algoritmo civil de Howard Hinnant).
pub fn dias_civis(ano: i32, mes: u32, dia: u32) -> i64 {
    let a = if mes <= 2 { ano - 1 } else { ano };
    let era = if a >= 0 { a } else { a - 399 } / 400;
    let yoe = a - era * 400;
    let mp = ((mes + 9) % 12) as i64;
    let doy = (153 * mp + 2) / 5 + dia as i64 - 1;
    let doe = yoe as i64 * 365 + yoe as i64 / 4 - yoe as i64 / 100 + doy;
    era as i64 * 146097 + doe
}

/// Próxima ocorrência do ritual a partir da referência: (ano, dias restantes).
pub fn proximo_ritual(ritual: &Ritual, referencia: (i32, u32, u32)) -> (i32, i64) {
    let (ano, _, _) = referencia;
    let ref_dias = dias_civis(referencia.0, referencia.1, referencia.2);
    for ano_candidato in [ano, ano + 1] {
        let dia = ritual.dia.min(dias_no_mes(ano_candidato, ritual.mes));
        let dias = dias_civis(ano_candidato, ritual.mes, dia);
        if dias >= ref_dias {
            return (ano_candidato, dias - ref_dias);
        }
    }
    unreachable!()
}

fn fmt_hora(h: f64) -> String {
    let h = h.rem_euclid(24.0);
    format!("{:02}:{:02}", h as i32, ((h.fract() * 60.0).round()) as i32 % 60)
}

/// Janelas (hora local do membro) em que a terra natal está entre 9h e 21h
/// e o membro também. Fusos muito distantes geram duas janelas (manhã de um
/// lado/noite do outro e vice-versa). Devolve (janelas locais, primeira
/// hora correspondente na terra natal).
pub fn janela_ligacao(fuso_membro: f64, fuso_origem: f64) -> Option<(String, String)> {
    let mut horas: Vec<(f64, f64)> = Vec::new();
    for hora_local in 9..=21 {
        let local = hora_local as f64;
        let origem = (local - fuso_membro + fuso_origem).rem_euclid(24.0);
        if (9.0..=21.0).contains(&origem) {
            horas.push((local, origem));
        }
    }
    let primeira_origem = horas.first()?.1;
    let mut segmentos: Vec<(f64, f64)> = Vec::new();
    for (local, _) in &horas {
        match segmentos.last_mut() {
            Some((_, fim)) if *local == *fim + 1.0 => *fim = *local,
            _ => segmentos.push((*local, *local)),
        }
    }
    let texto = segmentos.iter()
        .map(|(a, b)| format!("{}–{}", fmt_hora(*a), fmt_hora(b + 1.0)))
        .collect::<Vec<_>>().join(" e ");
    Some((texto, fmt_hora(primeira_origem)))
}

pub fn analisar(dados: &Valor) -> Result<Valor, String> {
    let (membros, fuso_origem) = validar_membros(dados)?;
    let mut por_pais: BTreeMap<String, i64> = BTreeMap::new();
    for m in &membros {
        *por_pais.entry(m.pais_atual.clone()).or_insert(0) += 1;
    }
    let painel: Vec<Valor> = membros.iter().map(|m| {
        let janela = janela_ligacao(m.fuso, fuso_origem);
        let (janelas, origem) = match &janela {
            Some((a, b)) => (a.clone(), b.clone()),
            None => ("—".into(), "—".into()),
        };
        Valor::objeto(vec![
            ("nome", Valor::Texto(m.nome.clone())),
            ("onde", Valor::Texto(format!("{}, {}", m.cidade_atual, m.pais_atual))),
            ("origem", Valor::Texto(m.origem.clone())),
            ("diferenca_fuso_h", Valor::Numero((m.fuso - fuso_origem).abs())),
            ("ligar_entre_local", Valor::Texto(janelas)),
            ("na_terra_natal_desde", Valor::Texto(origem)),
            ("interesses", Valor::textos(&m.interesses)),
        ])
    }).collect();

    let mut rituais: Vec<(i64, Valor)> = Vec::new();
    for m in &membros {
        for r in &m.rituais {
            let (ano, faltam) = proximo_ritual(r, DATA_REFERENCIA);
            rituais.push((faltam, Valor::objeto(vec![
                ("membro", Valor::Texto(m.nome.clone())),
                ("ritual", Valor::Texto(r.nome.clone())),
                ("data", Valor::Texto(format!("{ano:04}-{:02}-{:02}", r.mes, r.dia))),
                ("faltam_dias", Valor::Numero(faltam as f64)),
            ])));
        }
    }
    rituais.sort_by_key(|(faltam, _)| *faltam);

    let mut vinculos = Vec::new();
    for (i, a) in membros.iter().enumerate() {
        for b in &membros[i + 1..] {
            if a.origem.to_lowercase() != b.origem.to_lowercase() {
                continue;
            }
            let comuns: Vec<String> = a.interesses.iter()
                .filter(|x| b.interesses.contains(x)).cloned().collect();
            let dif = (a.fuso - b.fuso).abs();
            let pontos = (comuns.len() as f64 * 25.0 + (20.0 - dif * 2.0).max(0.0)
                + if a.pais_atual == b.pais_atual { 15.0 } else { 0.0 }).min(100.0);
            if pontos > 0.0 {
                vinculos.push((pontos, Valor::objeto(vec![
                    ("de", Valor::Texto(a.nome.clone())),
                    ("para", Valor::Texto(b.nome.clone())),
                    ("pontos", Valor::Numero(pontos.round())),
                    ("interesses_comuns", Valor::textos(&comuns)),
                    ("mesmo_pais", Valor::Bool(a.pais_atual == b.pais_atual)),
                ])));
            }
        }
    }
    vinculos.sort_by(|x, y| y.0.partial_cmp(&x.0).unwrap());

    let notas: Vec<(String, Valor)> = membros.iter()
        .filter(|m| !m.nota.is_empty())
        .map(|m| (m.nome.clone(), Valor::Texto(m.nota.clone()))).collect();

    Ok(Valor::objeto(vec![
        ("agente", Valor::Texto("ara274".into())),
        ("data_referencia", Valor::Texto("2026-12-16".into())),
        ("total_membros", Valor::Numero(membros.len() as f64)),
        ("total_paises", Valor::Numero(por_pais.len() as f64)),
        ("por_pais", Valor::Objeto(por_pais.into_iter()
            .map(|(k, v)| (k, Valor::Numero(v as f64))).collect())),
        ("painel", Valor::Lista(painel)),
        ("rituais_proximos", Valor::Lista(rituais.into_iter().map(|(_, v)| v).collect())),
        ("vinculos", Valor::Lista(vinculos.into_iter().map(|(_, v)| v).collect())),
        ("notas_mascaradas", Valor::Objeto(notas.into_iter().collect())),
        ("aviso", Valor::Texto("Organização local da sua lista; nenhum contato externo foi feito.".into())),
    ]))
}

pub fn dados_demo() -> Valor {
    crate::json::analisar(DEMO_JSON).expect("demo válida")
}

pub fn demo() -> Valor {
    let mut r = analisar(&dados_demo()).expect("demo válida");
    if let Valor::Objeto(m) = &mut r {
        m.insert("simulacao_local".into(), Valor::Bool(true));
        m.insert("rotulo".into(), Valor::Texto("simulação local offline com pessoas fictícias".into()));
    }
    r
}

pub const DEMO_JSON: &str = r#"{
  "fuso_origem": -3,
  "membros": [
    {"nome": "Beatriz", "pais_atual": "Portugal", "cidade_atual": "Lisboa", "origem": "Brasil", "fuso": 0,
     "interesses": ["festa junina", "forró", "futebol"],
     "rituais": [{"nome": "Aniversário da mãe", "mes": 12, "dia": 20},
                 {"nome": "Festa junina da comunidade", "mes": 6, "dia": 24}]},
    {"nome": "Rafael", "pais_atual": "Canadá", "cidade_atual": "Toronto", "origem": "Brasil", "fuso": -5,
     "interesses": ["futebol", "churrasco"],
     "rituais": [{"nome": "Chamada de domingo com os pais", "mes": 12, "dia": 21},
                 {"nome": "Carnaval no centro comunitário", "mes": 2, "dia": 14}]},
    {"nome": "Camila", "pais_atual": "Japão", "cidade_atual": "Nagoya", "origem": "Brasil", "fuso": 9,
     "interesses": ["forró", "culinária brasileira"],
     "rituais": [{"nome": "Aniversário da avó", "mes": 1, "dia": 5}]},
    {"nome": "João Pedro", "pais_atual": "Alemanha", "cidade_atual": "Berlim", "origem": "Brasil", "fuso": 1,
     "interesses": ["festa junina", "churrasco", "futebol"],
     "rituais": [{"nome": "Festa junina da comunidade", "mes": 6, "dia": 24},
                 {"nome": "Natal por vídeo com a família", "mes": 12, "dia": 25}]},
    {"nome": "Larissa", "pais_atual": "Austrália", "cidade_atual": "Sydney", "origem": "Brasil", "fuso": 11,
     "interesses": ["culinária brasileira", "futebol"],
     "rituais": [{"nome": "Aniversário do pai", "mes": 12, "dia": 18}]},
    {"nome": "Felipe", "pais_atual": "Portugal", "cidade_atual": "Porto", "origem": "Brasil", "fuso": 0,
     "interesses": ["forró", "festa junina"],
     "rituais": [{"nome": "Reveillon com a família por vídeo", "mes": 12, "dia": 31}]}
  ]
}"#;
