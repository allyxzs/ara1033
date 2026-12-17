//! Core: biodiversity risk assessment by factor (probability × impact),
//! overall reserve risk, prioritized prevention actions and threshold alerts.
//! Deterministic, offline, std-only. Illustrative assessment — it does not
//! replace official environmental management or enforcement.

use crate::json::{self, Valor};
use std::collections::BTreeMap;

pub const VERSAO: &str = "1.0.0";
pub const PORTA: u16 = 10330;
pub const DATA_REFERENCIA: &str = "2026-12-17";
pub const LIMIAR_PADRAO: i64 = 60;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    En,
    Pt,
    Es,
}

impl Lang {
    pub fn parse(s: &str) -> Result<Lang, String> {
        match s {
            "en" => Ok(Lang::En),
            "pt" | "pt-BR" => Ok(Lang::Pt),
            "es" => Ok(Lang::Es),
            outro => Err(format!("unsupported language: {outro} (use en, pt or es)")),
        }
    }
    pub fn codigo(&self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::Pt => "pt",
            Lang::Es => "es",
        }
    }
}

/// The four assessed risk factors, in stable matrix order.
pub const FATORES: [&str; 4] = ["habitat", "invasoras", "caca", "clima"];

pub fn nome_fator(fator: &str, lang: Lang) -> &'static str {
    match (fator, lang) {
        ("habitat", Lang::En) => "Habitat loss",
        ("habitat", Lang::Pt) => "Perda de habitat",
        ("habitat", Lang::Es) => "Pérdida de hábitat",
        ("invasoras", Lang::En) => "Invasive species",
        ("invasoras", Lang::Pt) => "Espécies invasoras",
        ("invasoras", Lang::Es) => "Especies invasoras",
        ("caca", Lang::En) => "Poaching",
        ("caca", Lang::Pt) => "Caça ilegal",
        ("caca", Lang::Es) => "Caza furtiva",
        ("clima", Lang::En) => "Climate stress",
        ("clima", Lang::Pt) => "Estresse climático",
        ("clima", Lang::Es) => "Estrés climático",
        _ => "Unknown factor",
    }
}

/// Prevention action catalogue per factor (two concrete actions each).
pub fn acoes_fator(fator: &str, lang: Lang) -> [&'static str; 2] {
    match (fator, lang) {
        ("habitat", Lang::En) => [
            "Restore degraded edges and connect habitat corridors",
            "Map fragmentation hotspots and fence priority crossings",
        ],
        ("habitat", Lang::Pt) => [
            "Restaurar bordas degradadas e conectar corredores de habitat",
            "Mapear pontos de fragmentação e cercar travessias prioritárias",
        ],
        ("habitat", Lang::Es) => [
            "Restaurar bordes degradados y conectar corredores de hábitat",
            "Mapear puntos de fragmentación y cercar cruces prioritarios",
        ],
        ("invasoras", Lang::En) => [
            "Survey entry points and remove invasive stands before seeding",
            "Quarantine boats, boots and gear arriving from infested areas",
        ],
        ("invasoras", Lang::Pt) => [
            "Vistoriar pontos de entrada e remover invasoras antes da frutificação",
            "Quarentenar barcos, botas e equipamentos vindos de áreas infestadas",
        ],
        ("invasoras", Lang::Es) => [
            "Inspeccionar puntos de entrada y retirar invasoras antes de fructificar",
            "Poner en cuarentena barcos, botas y equipos de zonas infestadas",
        ],
        ("caca", Lang::En) => [
            "Increase patrols on access trails during peak poaching hours",
            "Run a community reporting channel and protect informant anonymity",
        ],
        ("caca", Lang::Pt) => [
            "Reforçar patrulhas nas trilhas de acesso nos horários críticos",
            "Manter canal comunitário de denúncias com anonimato garantido",
        ],
        ("caca", Lang::Es) => [
            "Reforzar patrullas en senderos de acceso en horas críticas",
            "Mantener un canal comunitario de denuncias con anonimato garantizado",
        ],
        ("clima", Lang::En) => [
            "Protect water refuges and shade corridors for dry-season stress",
            "Monitor fire risk daily and pre-position response equipment",
        ],
        ("clima", Lang::Pt) => [
            "Proteger refúgios de água e corredores de sombra na seca",
            "Monitorar risco de fogo diariamente e pré-posicionar equipamentos",
        ],
        ("clima", Lang::Es) => [
            "Proteger refugios de agua y corredores de sombra en la sequía",
            "Monitorear el riesgo de incendio a diario y preposicionar equipos",
        ],
        _ => ["Review the factor with the reserve team", "Record evidence and reassess"],
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Fator {
    pub id: &'static str,
    pub probabilidade: i64,
    pub impacto: i64,
    pub risco: i64,             // probability × impact, 1..=25
    pub risco_normalizado: i64, // 0..=100
    pub nivel: &'static str,    // low | medium | high
    pub semaforo: &'static str, // green | yellow | red
}

#[derive(Debug, Clone, PartialEq)]
pub struct Avaliacao {
    pub reserva: String,
    pub area_ha: Option<i64>,
    pub especies_monitoradas: Option<i64>,
    pub fatores: Vec<Fator>,
    pub risco_geral: i64, // 0..=100
    pub nivel_geral: &'static str,
    pub semaforo_geral: &'static str,
    pub limiar_alerta: i64,
    pub alertas: Vec<&'static str>,
}

/// Traffic light for a 1..=25 factor score.
pub fn nivel_de_risco(risco: i64) -> (&'static str, &'static str) {
    if risco >= 15 {
        ("high", "red")
    } else if risco >= 8 {
        ("medium", "yellow")
    } else {
        ("low", "green")
    }
}

/// Traffic light for a 0..=100 normalized score.
pub fn nivel_normalizado(norm: i64) -> (&'static str, &'static str) {
    if norm >= 60 {
        ("high", "red")
    } else if norm >= 32 {
        ("medium", "yellow")
    } else {
        ("low", "green")
    }
}

pub fn avaliar_fator(id: &'static str, probabilidade: i64, impacto: i64) -> Fator {
    let risco = probabilidade * impacto;
    let (nivel, semaforo) = nivel_de_risco(risco);
    Fator {
        id,
        probabilidade,
        impacto,
        risco,
        risco_normalizado: risco * 4,
        nivel,
        semaforo,
    }
}

/// Overall risk: 60% mean of normalized factor risks + 40% worst factor,
/// so one critical factor cannot hide behind three calm ones.
pub fn risco_geral(fatores: &[Fator]) -> i64 {
    if fatores.is_empty() {
        return 0;
    }
    let soma: i64 = fatores.iter().map(|f| f.risco_normalizado).sum();
    let media = soma as f64 / fatores.len() as f64;
    let pior = fatores.iter().map(|f| f.risco_normalizado).max().unwrap_or(0) as f64;
    (0.6 * media + 0.4 * pior).round() as i64
}

/// Factors sorted for action: highest risk first, matrix order breaks ties.
pub fn priorizados(fatores: &[Fator]) -> Vec<Fator> {
    let mut ordenados = fatores.to_vec();
    ordenados.sort_by(|a, b| {
        b.risco
            .cmp(&a.risco)
            .then_with(|| posicao(a.id).cmp(&posicao(b.id)))
    });
    ordenados
}

fn posicao(id: &str) -> usize {
    FATORES.iter().position(|f| *f == id).unwrap_or(usize::MAX)
}

fn inteiro(mapa: &BTreeMap<String, Valor>, chave: &str) -> Result<i64, String> {
    match mapa.get(chave) {
        Some(Valor::Numero(n)) if n.fract() == 0.0 => Ok(*n as i64),
        Some(_) => Err(format!("field {chave} must be an integer")),
        None => Err(format!("missing required field: {chave}")),
    }
}

fn inteiro_opcional(mapa: &BTreeMap<String, Valor>, chave: &str) -> Result<Option<i64>, String> {
    match mapa.get(chave) {
        None => Ok(None),
        Some(_) => inteiro(mapa, chave).map(Some),
    }
}

/// Parses and assesses a flat JSON object:
/// {"reserva":"...","habitat_probabilidade":3,"habitat_impacto":4, ...}
/// Probability and impact are integers from 1 to 5 for each of the four
/// factors; "limiar_alerta" (0..=100, default 60) sets the alert threshold.
pub fn avaliar(texto_json: &str) -> Result<Avaliacao, String> {
    let mapa = json::parse_objeto(texto_json)?;
    let reserva = match mapa.get("reserva") {
        Some(Valor::Texto(s)) if !s.trim().is_empty() => s.trim().to_string(),
        _ => return Err("missing required field: reserva (reserve name)".to_string()),
    };
    let area_ha = inteiro_opcional(&mapa, "area_ha")?;
    if let Some(a) = area_ha {
        if a <= 0 {
            return Err("field area_ha must be positive".to_string());
        }
    }
    let especies_monitoradas = inteiro_opcional(&mapa, "especies_monitoradas")?;
    if let Some(e) = especies_monitoradas {
        if e < 0 {
            return Err("field especies_monitoradas cannot be negative".to_string());
        }
    }
    let limiar_alerta = inteiro_opcional(&mapa, "limiar_alerta")?.unwrap_or(LIMIAR_PADRAO);
    if !(0..=100).contains(&limiar_alerta) {
        return Err("field limiar_alerta must be between 0 and 100".to_string());
    }
    let mut fatores = Vec::new();
    for id in FATORES {
        let p = inteiro(&mapa, &format!("{id}_probabilidade"))?;
        let i = inteiro(&mapa, &format!("{id}_impacto"))?;
        if !(1..=5).contains(&p) {
            return Err(format!("field {id}_probabilidade must be between 1 and 5"));
        }
        if !(1..=5).contains(&i) {
            return Err(format!("field {id}_impacto must be between 1 and 5"));
        }
        fatores.push(avaliar_fator(id, p, i));
    }
    let geral = risco_geral(&fatores);
    let (nivel_geral, semaforo_geral) = nivel_normalizado(geral);
    let alertas = fatores
        .iter()
        .filter(|f| f.risco_normalizado >= limiar_alerta)
        .map(|f| f.id)
        .collect();
    Ok(Avaliacao {
        reserva,
        area_ha,
        especies_monitoradas,
        fatores,
        risco_geral: geral,
        nivel_geral,
        semaforo_geral,
        limiar_alerta,
        alertas,
    })
}

pub const DEMO_JSON: &str = r#"{"reserva":"Vale do Amanhecer Reserve","area_ha":12500,"especies_monitoradas":342,"habitat_probabilidade":3,"habitat_impacto":4,"invasoras_probabilidade":4,"invasoras_impacto":4,"caca_probabilidade":2,"caca_impacto":5,"clima_probabilidade":3,"clima_impacto":5,"limiar_alerta":60}"#;

pub fn demo_avaliacao() -> Avaliacao {
    avaliar(DEMO_JSON).expect("demo válida")
}

/// Serializes an assessment as JSON with factor names and actions in `lang`.
pub fn para_json(a: &Avaliacao, lang: Lang) -> String {
    let fatores: Vec<String> = a
        .fatores
        .iter()
        .map(|f| {
            let acoes: Vec<String> = acoes_fator(f.id, lang).iter().map(|s| json::texto(s)).collect();
            format!(
                "{{\"fator\":{},\"nome\":{},\"probabilidade\":{},\"impacto\":{},\"risco\":{},\"risco_normalizado\":{},\"nivel\":{},\"semaforo\":{},\"acoes\":[{}]}}",
                json::texto(f.id),
                json::texto(nome_fator(f.id, lang)),
                f.probabilidade,
                f.impacto,
                f.risco,
                f.risco_normalizado,
                json::texto(f.nivel),
                json::texto(f.semaforo),
                acoes.join(",")
            )
        })
        .collect();
    let mut acoes_priorizadas: Vec<String> = Vec::new();
    for (idx, f) in priorizados(&a.fatores).iter().enumerate() {
        for acao in acoes_fator(f.id, lang) {
            acoes_priorizadas.push(format!(
                "{{\"prioridade\":{},\"fator\":{},\"nome\":{},\"risco\":{},\"acao\":{}}}",
                idx + 1,
                json::texto(f.id),
                json::texto(nome_fator(f.id, lang)),
                f.risco,
                json::texto(acao)
            ));
        }
    }
    let alertas: Vec<String> = a
        .alertas
        .iter()
        .map(|id| {
            let f = a.fatores.iter().find(|f| f.id == *id).expect("alerta válido");
            format!(
                "{{\"fator\":{},\"nome\":{},\"risco_normalizado\":{},\"limiar\":{}}}",
                json::texto(id),
                json::texto(nome_fator(id, lang)),
                f.risco_normalizado,
                a.limiar_alerta
            )
        })
        .collect();
    format!(
        "{{\"agente\":\"ara1033\",\"reserva\":{},\"area_ha\":{},\"especies_monitoradas\":{},\"data_referencia\":{},\"idioma\":{},\"risco_geral\":{},\"nivel_geral\":{},\"semaforo_geral\":{},\"limiar_alerta\":{},\"fatores\":[{}],\"acoes_priorizadas\":[{}],\"alertas\":[{}],\"simulacao_local\":true}}",
        json::texto(&a.reserva),
        a.area_ha.map(|v| v.to_string()).unwrap_or_else(|| "null".into()),
        a.especies_monitoradas.map(|v| v.to_string()).unwrap_or_else(|| "null".into()),
        json::texto(DATA_REFERENCIA),
        json::texto(lang.codigo()),
        a.risco_geral,
        json::texto(a.nivel_geral),
        json::texto(a.semaforo_geral),
        a.limiar_alerta,
        fatores.join(","),
        acoes_priorizadas.join(","),
        alertas.join(",")
    )
}

pub fn demo(lang: Lang) -> String {
    para_json(&demo_avaliacao(), lang)
}

pub fn proteger(texto_json: &str, lang: Lang) -> Result<String, String> {
    Ok(para_json(&avaliar(texto_json)?, lang))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn semaforos_por_faixa() {
        assert_eq!(nivel_de_risco(1), ("low", "green"));
        assert_eq!(nivel_de_risco(7), ("low", "green"));
        assert_eq!(nivel_de_risco(8), ("medium", "yellow"));
        assert_eq!(nivel_de_risco(14), ("medium", "yellow"));
        assert_eq!(nivel_de_risco(15), ("high", "red"));
        assert_eq!(nivel_de_risco(25), ("high", "red"));
    }

    #[test]
    fn demo_valores_conferidos() {
        let a = demo_avaliacao();
        let riscos: Vec<i64> = a.fatores.iter().map(|f| f.risco).collect();
        assert_eq!(riscos, vec![12, 16, 10, 15]);
        assert_eq!(a.risco_geral, 57);
        assert_eq!(a.semaforo_geral, "yellow");
        assert_eq!(a.alertas, vec!["invasoras", "clima"]);
    }

    #[test]
    fn prioridade_maior_risco_primeiro() {
        let a = demo_avaliacao();
        let ordem: Vec<&str> = priorizados(&a.fatores).iter().map(|f| f.id).collect();
        assert_eq!(ordem, vec!["invasoras", "clima", "habitat", "caca"]);
    }

    #[test]
    fn limiar_configuravel_muda_alertas() {
        let json = DEMO_JSON.replace("\"limiar_alerta\":60", "\"limiar_alerta\":40");
        let a = avaliar(&json).unwrap();
        assert_eq!(a.alertas.len(), 4);
        let json = DEMO_JSON.replace("\"limiar_alerta\":60", "\"limiar_alerta\":100");
        assert!(avaliar(&json).unwrap().alertas.is_empty());
    }

    #[test]
    fn validacao_rejeita_fora_da_faixa_e_ausentes() {
        assert!(avaliar("{}").is_err());
        let ruim = DEMO_JSON.replace("\"habitat_probabilidade\":3", "\"habitat_probabilidade\":6");
        assert!(avaliar(&ruim).unwrap_err().contains("habitat_probabilidade"));
        let ruim = DEMO_JSON.replace("\"limiar_alerta\":60", "\"limiar_alerta\":101");
        assert!(avaliar(&ruim).is_err());
    }

    #[test]
    fn nomes_e_acoes_nos_tres_idiomas() {
        for lang in [Lang::En, Lang::Pt, Lang::Es] {
            for fator in FATORES {
                assert!(!nome_fator(fator, lang).is_empty());
                assert!(acoes_fator(fator, lang).iter().all(|a| a.len() > 10));
            }
            let d = demo(lang);
            assert!(d.contains(&format!("\"idioma\":\"{}\"", lang.codigo())));
        }
        assert!(demo(Lang::Pt).contains("Espécies invasoras"));
        assert!(demo(Lang::Es).contains("Especies invasoras"));
        assert!(demo(Lang::En).contains("Invasive species"));
    }
}
