use crate::nucleo::{map_objects, Kbo, RESONANCES};

fn color(class: &str) -> &'static str {
    match class {
        "resonant" => "#93c5fd",
        "scattered" => "#f472b6",
        "detached" => "#facc15",
        _ => "#34d399",
    }
}

/// Belt scatter map: semi-major axis (log scale, AU) x eccentricity,
/// with Neptune resonance bands. Deterministic byte-for-byte.
pub fn chart_svg(objects: &[Kbo]) -> String {
    let s = map_objects(objects).expect("demo objects are valid");
    // Plot area: x 90..830 maps log10(a) for a in 30..1000; y 90..390 maps e 0.9..0.
    let x = |a: f64| 90.0 + (a.log10() - 30f64.log10()) / (1000f64.log10() - 30f64.log10()) * 740.0;
    let y = |e: f64| 390.0 - e / 0.9 * 300.0;
    let mut out = String::new();
    out.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 880 460\" role=\"img\" aria-label=\"Kuiper belt scatter map\">\n");
    out.push_str("<rect width=\"880\" height=\"460\" fill=\"#050b18\"/><text x=\"40\" y=\"44\" font-family=\"monospace\" font-size=\"24\" font-weight=\"700\" fill=\"#eaf4ff\">ARA 1455 — Kuiper belt scatter map (a x e)</text>\n");
    for (label, centre) in RESONANCES {
        out.push_str(&format!(
            "<rect x=\"{:.1}\" y=\"90\" width=\"{:.1}\" height=\"300\" fill=\"#93c5fd\" opacity=\"0.13\"/><text x=\"{:.1}\" y=\"82\" font-family=\"monospace\" font-size=\"14\" font-weight=\"700\" fill=\"#93c5fd\" text-anchor=\"middle\">{} {:.1} AU</text>\n",
            x(centre - 1.2), x(centre + 1.2) - x(centre - 1.2), x(centre), label, centre
        ));
    }
    for tick in [30.0, 40.0, 50.0, 70.0, 100.0, 200.0, 500.0, 1000.0] {
        out.push_str(&format!(
            "<line x1=\"{:.1}\" y1=\"90\" x2=\"{:.1}\" y2=\"390\" stroke=\"#ffffff\" opacity=\"0.08\"/><text x=\"{:.1}\" y=\"412\" font-family=\"monospace\" font-size=\"13\" fill=\"#a9c6e8\" text-anchor=\"middle\">{:.0}</text>\n",
            x(tick), x(tick), x(tick), tick
        ));
    }
    for tick in [0.0, 0.3, 0.6, 0.9] {
        out.push_str(&format!(
            "<line x1=\"90\" y1=\"{:.1}\" x2=\"830\" y2=\"{:.1}\" stroke=\"#ffffff\" opacity=\"0.08\"/><text x=\"80\" y=\"{:.1}\" font-family=\"monospace\" font-size=\"13\" fill=\"#a9c6e8\" text-anchor=\"end\">{:.1}</text>\n",
            y(tick), y(tick), y(tick) + 4.0, tick
        ));
    }
    out.push_str("<text x=\"460\" y=\"440\" font-family=\"monospace\" font-size=\"14\" fill=\"#a9c6e8\" text-anchor=\"middle\">semi-major axis a (AU, log scale)</text>\n");
    out.push_str("<text x=\"26\" y=\"240\" font-family=\"monospace\" font-size=\"14\" fill=\"#a9c6e8\" text-anchor=\"middle\" transform=\"rotate(-90 26 240)\">eccentricity e</text>\n");
    for m in &s.objects {
        out.push_str(&format!(
            "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"9\" fill=\"{}\" stroke=\"#ffffff\" stroke-width=\"2\"/><text x=\"{:.1}\" y=\"{:.1}\" font-family=\"monospace\" font-size=\"13\" font-weight=\"700\" fill=\"#ffffff\">{}</text>\n",
            x(m.a), y(m.e), color(m.class), x(m.a) + 13.0, y(m.e) + 4.0, m.name
        ));
    }
    out.push_str("</svg>\n");
    out
}
