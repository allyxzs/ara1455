//! Core of ARA 1455 Kuiper Belt Mapper.
//! Approximate real orbital elements for well-known trans-Neptunian objects.
//! Classification is a transparent heuristic (see README honest limits), not
//! a dynamical integration: proximity to a Neptune resonance does not by
//! itself prove resonant libration.

#[derive(Debug, Clone, PartialEq)]
pub struct Kbo {
    pub name: String,
    pub a: f64, // semi-major axis, AU
    pub e: f64, // eccentricity
    pub i: f64, // inclination, degrees
}

#[derive(Debug, Clone, PartialEq)]
pub struct Mapped {
    pub name: String,
    pub a: f64,
    pub e: f64,
    pub i: f64,
    pub q: f64,      // perihelion a(1-e), AU
    pub big_q: f64,  // aphelion a(1+e), AU
    pub period: f64, // Kepler P = a^1.5, years
    pub class: &'static str, // classical|resonant|scattered|detached
    pub resonance: Option<&'static str>, // nearest labelled resonance if close
}

#[derive(Debug, Clone, PartialEq)]
pub struct ClassStats {
    pub class: &'static str,
    pub count: usize,
    pub mean_a: f64,
    pub mean_e: f64,
    pub mean_i: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Summary {
    pub count: usize,
    pub mean_a: f64,
    pub mean_e: f64,
    pub widest: String, // largest aphelion
    pub objects: Vec<Mapped>, // sorted by semi-major axis
    pub stats: Vec<ClassStats>,
}

/// Neptune mean-motion resonances (label, centre in AU).
pub const RESONANCES: [(&str, f64); 3] = [("3:2", 39.4), ("2:1", 47.8), ("5:2", 55.4)];

pub fn perihelion(a: f64, e: f64) -> f64 { round2(a * (1.0 - e)) }
pub fn aphelion(a: f64, e: f64) -> f64 { round2(a * (1.0 + e)) }
pub fn period_years(a: f64) -> f64 { round1(a.powf(1.5)) }

pub fn nearest_resonance(a: f64) -> Option<&'static str> {
    RESONANCES.iter()
        .min_by(|x, y| (a - x.1).abs().partial_cmp(&(a - y.1).abs()).unwrap())
        .filter(|(_, centre)| (a - centre).abs() <= 1.2)
        .map(|(label, _)| *label)
}

/// Simplified dynamical class from a/e/q bands:
/// detached: q >= 40 AU and a >= 75 AU (Sedna-like, beyond Neptune's reach);
/// resonant: within 1.2 AU of a labelled Neptune resonance centre;
/// scattered: e > 0.30 (strongly Neptune-scattered orbit);
/// classical: everything else (main belt, incl. hot classicals).
pub fn classify(a: f64, e: f64) -> &'static str {
    if perihelion(a, e) >= 40.0 && a >= 75.0 {
        "detached"
    } else if nearest_resonance(a).is_some() {
        "resonant"
    } else if e > 0.30 {
        "scattered"
    } else {
        "classical"
    }
}

fn round1(v: f64) -> f64 { (v * 10.0).round() / 10.0 }
fn round2(v: f64) -> f64 { (v * 100.0).round() / 100.0 }
fn round3(v: f64) -> f64 { (v * 1000.0).round() / 1000.0 }

pub fn map_objects(objects: &[Kbo]) -> Result<Summary, String> {
    if objects.is_empty() {
        return Err("no objects".into());
    }
    let mut mapped = Vec::new();
    for o in objects {
        if o.name.is_empty() {
            return Err("object without name".into());
        }
        if !(5.0..=2000.0).contains(&o.a) {
            return Err(format!("semi-major axis out of 5..2000 AU in {}", o.name));
        }
        if !(0.0..0.95).contains(&o.e) {
            return Err(format!("eccentricity out of 0..0.95 in {}", o.name));
        }
        if !(0.0..=180.0).contains(&o.i) {
            return Err(format!("inclination out of 0..180 deg in {}", o.name));
        }
        mapped.push(Mapped {
            name: o.name.clone(),
            a: o.a, e: o.e, i: o.i,
            q: perihelion(o.a, o.e),
            big_q: aphelion(o.a, o.e),
            period: period_years(o.a),
            class: classify(o.a, o.e),
            resonance: nearest_resonance(o.a),
        });
    }
    mapped.sort_by(|x, y| x.a.partial_cmp(&y.a).unwrap());
    let stats = ["classical", "resonant", "scattered", "detached"].iter().map(|&class| {
        let group: Vec<&Mapped> = mapped.iter().filter(|m| m.class == class).collect();
        let n = group.len();
        let mean = |f: fn(&Mapped) -> f64| if n == 0 { 0.0 } else {
            round3(group.iter().map(|m| f(m)).sum::<f64>() / n as f64)
        };
        ClassStats { class, count: n, mean_a: mean(|m| m.a), mean_e: mean(|m| m.e), mean_i: mean(|m| m.i) }
    }).collect();
    let widest = mapped.iter().max_by(|x, y| x.big_q.partial_cmp(&y.big_q).unwrap())
        .unwrap().name.clone();
    Ok(Summary {
        count: mapped.len(),
        mean_a: round2(mapped.iter().map(|m| m.a).sum::<f64>() / mapped.len() as f64),
        mean_e: round3(mapped.iter().map(|m| m.e).sum::<f64>() / mapped.len() as f64),
        widest,
        objects: mapped,
        stats,
    })
}

/// Approximate real elements (a AU, e, i deg), fixed for a deterministic demo.
pub fn demo_objects() -> Vec<Kbo> {
    let rows = [
        ("Pluto", 39.48, 0.249, 17.16),
        ("Eris", 67.78, 0.440, 44.19),
        ("Makemake", 45.56, 0.159, 28.98),
        ("Haumea", 43.22, 0.195, 28.19),
        ("Quaoar", 43.69, 0.039, 7.99),
        ("Orcus", 39.40, 0.227, 20.57),
        ("Sedna", 506.0, 0.845, 11.93),
        ("Gonggong", 67.49, 0.506, 30.70),
        ("Varuna", 42.90, 0.052, 17.20),
        ("Ixion", 39.74, 0.241, 19.59),
    ];
    rows.iter().map(|&(name, a, e, i)| Kbo { name: name.into(), a, e, i }).collect()
}

pub fn summary_json(s: &Summary) -> String {
    let items: Vec<String> = s.objects.iter().map(|m| format!(
        "{{\"name\":\"{}\",\"a\":{},\"e\":{},\"i\":{},\"q\":{},\"Q\":{},\"period\":{},\"class\":\"{}\",\"resonance\":{}}}",
        crate::json::escape(&m.name), m.a, m.e, m.i, m.q, m.big_q, m.period, m.class,
        m.resonance.map(|r| format!("\"{}\"", r)).unwrap_or_else(|| "null".into())
    )).collect();
    let stats: Vec<String> = s.stats.iter().map(|c| format!(
        "{{\"class\":\"{}\",\"count\":{},\"mean_a\":{},\"mean_e\":{},\"mean_i\":{}}}",
        c.class, c.count, c.mean_a, c.mean_e, c.mean_i
    )).collect();
    let res: Vec<String> = RESONANCES.iter()
        .map(|(label, centre)| format!("{{\"label\":\"{}\",\"a\":{}}}", label, centre)).collect();
    format!(
        "{{\"agent\":\"ara1455\",\"date\":\"2026-12-18\",\"count\":{},\"mean_a\":{},\"mean_e\":{},\"widest\":\"{}\",\"resonances\":[{}],\"stats\":[{}],\"objects\":[{}]}}",
        s.count, s.mean_a, s.mean_e, crate::json::escape(&s.widest),
        res.join(","), stats.join(","), items.join(",")
    )
}
