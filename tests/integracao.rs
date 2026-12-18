use ara1455::grafico::chart_svg;
use ara1455::json::parse_objects;
use ara1455::nucleo::{
    aphelion, classify, demo_objects, map_objects, nearest_resonance, perihelion,
    period_years, summary_json, Kbo,
};
use ara1455::web::PAGE;

#[test]
fn demo_classes_and_stats() {
    let s = map_objects(&demo_objects()).unwrap();
    assert_eq!(s.count, 10);
    assert_eq!(s.widest, "Sedna");
    let count = |c: &str| s.stats.iter().find(|x| x.class == c).unwrap().count;
    assert_eq!(count("classical"), 4);
    assert_eq!(count("resonant"), 3);
    assert_eq!(count("scattered"), 2);
    assert_eq!(count("detached"), 1);
    assert_eq!(s.objects[0].name, "Orcus"); // sorted by a
    assert_eq!(s.objects[9].name, "Sedna");
}

#[test]
fn kepler_and_apsides() {
    assert_eq!(perihelion(39.48, 0.249), 29.65); // Pluto q
    assert_eq!(aphelion(39.48, 0.249), 49.31); // Pluto Q
    assert_eq!(period_years(39.48), 248.1);
    assert_eq!(perihelion(506.0, 0.845), 78.43); // Sedna q
    assert_eq!(period_years(1.0), 1.0);
}

#[test]
fn classification_bands() {
    assert_eq!(classify(39.48, 0.249), "resonant"); // Pluto 3:2
    assert_eq!(classify(47.8, 0.10), "resonant"); // 2:1 centre
    assert_eq!(classify(55.4, 0.40), "resonant"); // 5:2 beats scattered
    assert_eq!(classify(67.78, 0.440), "scattered"); // Eris
    assert_eq!(classify(506.0, 0.845), "detached"); // Sedna
    assert_eq!(classify(43.69, 0.039), "classical"); // Quaoar
    assert_eq!(classify(42.90, 0.052), "classical"); // Varuna, q>40 but main belt
    assert_eq!(nearest_resonance(39.4), Some("3:2"));
    assert_eq!(nearest_resonance(45.56), None); // Makemake
}

#[test]
fn errors() {
    assert!(map_objects(&[]).is_err());
    let bad_e = vec![Kbo { name: "x".into(), a: 40.0, e: 1.2, i: 0.0 }];
    assert!(map_objects(&bad_e).is_err());
    let bad_a = vec![Kbo { name: "x".into(), a: 1.0, e: 0.1, i: 0.0 }];
    assert!(map_objects(&bad_a).is_err());
    assert!(parse_objects("{}").is_err());
}

#[test]
fn parse_example_and_json() {
    let raw = std::fs::read_to_string("exemplo/objetos.json").unwrap();
    let objects = parse_objects(&raw).unwrap();
    assert_eq!(objects.len(), 10);
    let s = map_objects(&objects).unwrap();
    let j = summary_json(&s);
    assert!(j.contains("\"widest\":\"Sedna\""));
    assert!(j.contains("\"resonance\":\"3:2\""));
    assert!(j.contains("\"class\":\"detached\""));
}

#[test]
fn chart_deterministic() {
    assert_eq!(chart_svg(&demo_objects()), chart_svg(&demo_objects()));
    let svg = chart_svg(&demo_objects());
    for needle in ["Pluto", "Sedna", "3:2 39.4 AU", "2:1 47.8 AU", "5:2 55.4 AU", "#93c5fd"] {
        assert!(svg.contains(needle), "missing {needle}");
    }
}

#[test]
fn trilingual_page() {
    for needle in ["en:{", "pt:{", "es:{", "localStorage", "ara1455-lang",
                   "data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"",
                   "/api/map", "#93c5fd"] {
        assert!(PAGE.contains(needle), "missing {needle}");
    }
    // Every i18n key must exist in all three dictionaries.
    for key in ["title", "subtitle", "map", "detail", "stats", "try", "tryhint",
                "analyze", "limits", "all", "classical", "resonant", "scattered",
                "detached", "axis_a", "axis_e", "resonance", "perihelion",
                "aphelion", "period", "inclination", "semi", "eccen",
                "class_label", "objects", "mean_a", "widest", "click_hint",
                "ok", "err", "years", "au"] {
        let n = PAGE.matches(&format!("{{{key}:\"")).count()
            + PAGE.matches(&format!(",{key}:\"")).count();
        assert_eq!(n, 3, "key {key}");
    }
}

#[test]
fn readmes_trilingual() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(f).unwrap();
        for link in ["README.pt-BR.md", "README.es.md", "assets/demo.gif",
                     "assets/print.png", "assets/grafico.svg", "14550"] {
            assert!(txt.contains(link), "{f} missing {link}");
        }
    }
}
