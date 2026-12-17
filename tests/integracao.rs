use ara1033::nucleo::Lang;
use ara1033::{grafico, json, nucleo, web};
use std::collections::BTreeSet;

#[test]
fn demo_valores_conferidos() {
    let d = nucleo::demo(Lang::En);
    assert!(d.contains("\"risco_geral\":57"), "{d}");
    assert!(d.contains("\"semaforo_geral\":\"yellow\""), "{d}");
    assert!(d.contains("\"simulacao_local\":true"), "{d}");
    assert!(d.contains("\"data_referencia\":\"2026-12-17\""), "{d}");
}

#[test]
fn matriz_semaforos_e_alertas() {
    let a = nucleo::demo_avaliacao();
    let semaforos: Vec<&str> = a.fatores.iter().map(|f| f.semaforo).collect();
    assert_eq!(semaforos, vec!["yellow", "red", "yellow", "red"]);
    assert_eq!(a.alertas, vec!["invasoras", "clima"]);
    // Calm reserve: everything green, no alerts.
    let calma = nucleo::avaliar(
        "{\"reserva\":\"Calm\",\"habitat_probabilidade\":1,\"habitat_impacto\":2,\
         \"invasoras_probabilidade\":1,\"invasoras_impacto\":1,\"caca_probabilidade\":2,\
         \"caca_impacto\":2,\"clima_probabilidade\":1,\"clima_impacto\":3}",
    )
    .unwrap();
    assert_eq!(calma.semaforo_geral, "green");
    assert!(calma.alertas.is_empty());
    assert_eq!(calma.limiar_alerta, 60);
}

#[test]
fn acoes_priorizadas_ordenadas() {
    let d = nucleo::demo(Lang::En);
    let d = &d[d.find("\"acoes_priorizadas\"").unwrap()..];
    let pos_invasoras = d.find("Survey entry points").unwrap();
    let pos_clima = d.find("Protect water refuges").unwrap();
    let pos_habitat = d.find("Restore degraded edges").unwrap();
    assert!(pos_invasoras < pos_clima && pos_clima < pos_habitat, "{d}");
    assert!(d.contains("\"prioridade\":1,\"fator\":\"invasoras\""), "{d}");
}

#[test]
fn proteger_exemplo_e_erros() {
    let exemplo = std::fs::read_to_string("exemplo/reserva.json").unwrap();
    let saida = nucleo::proteger(&exemplo, Lang::Pt).unwrap();
    assert!(saida.contains("Guardião") || saida.contains("Espécies invasoras"), "{saida}");
    assert!(nucleo::proteger("não é json", Lang::En).is_err());
    assert!(Lang::parse("fr").is_err());
    assert_eq!(Lang::parse("pt-BR").unwrap(), Lang::Pt);
}

#[test]
fn json_objeto_plano_e_escapes() {
    let m = json::parse_objeto("{\"a\":\"oi \\\"mundo\\\"\",\"n\":42,\"b\":true}").unwrap();
    assert_eq!(m["a"], json::Valor::Texto("oi \"mundo\"".to_string()));
    assert_eq!(m["n"], json::Valor::Numero(42.0));
    assert_eq!(m["b"], json::Valor::Bool(true));
}

#[test]
fn grafico_deterministico_com_valores() {
    let g = grafico::grafico_svg();
    assert_eq!(g, grafico::grafico_svg());
    assert!(g.contains("overall risk 57/100"), "{g}");
    assert!(g.contains("Invasive species"), "{g}");
    assert!(g.contains("#f5b942"), "{g}");
}

fn chaves_do_dicionario(pagina: &str, idioma: &str) -> BTreeSet<String> {
    let inicio = pagina
        .find(&format!("\n{idioma}:{{"))
        .unwrap_or_else(|| panic!("dicionário {idioma} ausente"));
    let resto = &pagina[inicio + idioma.len() + 3..];
    let fim = resto.find("\n}").expect("fim do dicionário");
    resto[..fim]
        .lines()
        .filter_map(|linha| {
            let linha = linha.trim();
            let (chave, _) = linha.split_once(":\"")?;
            if !chave.is_empty()
                && chave.chars().all(|c| c.is_ascii_lowercase() || c == '_')
            {
                Some(chave.to_string())
            } else {
                None
            }
        })
        .collect()
}

#[test]
fn pagina_trilingue_completa() {
    let en = chaves_do_dicionario(web::PAGINA, "en");
    let pt = chaves_do_dicionario(web::PAGINA, "pt");
    let es = chaves_do_dicionario(web::PAGINA, "es");
    assert!(en.len() >= 25, "chaves en: {}", en.len());
    assert_eq!(en, pt, "en e pt divergem");
    assert_eq!(en, es, "en e es divergem");
    assert!(web::PAGINA.contains("data-lang=\"en\""));
    assert!(web::PAGINA.contains("data-lang=\"pt\""));
    assert!(web::PAGINA.contains("data-lang=\"es\""));
    assert!(web::PAGINA.contains("localStorage.getItem(\"ara1033-lang\")||\"en\""));
    assert!(web::PAGINA.contains("document.documentElement.lang"));
    assert!(web::PAGINA.contains("<html lang=\"en\">"));
    assert!(!web::PAGINA.contains("http://cdn") && !web::PAGINA.contains("https://cdn"));
}

#[test]
fn readmes_trilingues_existem_e_se_linkam() {
    let en = std::fs::read_to_string("README.md").unwrap();
    let pt = std::fs::read_to_string("README.pt-BR.md").unwrap();
    let es = std::fs::read_to_string("README.es.md").unwrap();
    for readme in [&en, &pt, &es] {
        assert!(readme.contains("README.md"), "link README.md");
        assert!(readme.contains("README.pt-BR.md"), "link pt");
        assert!(readme.contains("README.es.md"), "link es");
        assert!(readme.contains("assets/demo.gif"));
        assert!(readme.contains("assets/print.png"));
        assert!(readme.contains("assets/grafico.svg"));
        assert!(readme.contains("127.0.0.1:10330"));
    }
    assert!(en.contains("does not replace"));
    assert!(pt.contains("não substitui"));
    assert!(es.contains("No sustituye"));
}
