use ara1455::grafico::chart_svg;
use ara1455::json::parse_objects;
use ara1455::nucleo::{demo_objects, map_objects, summary_json, Summary};
use ara1455::web::PAGE;
use std::io::{Read, Write};
use std::net::TcpListener;

fn show(s: &Summary, lang: &str) {
    let title = match lang {
        "pt" => "ARA 1455 — Mapeador do Cinturão de Kuiper (demo, 2026-12-18)",
        "es" => "ARA 1455 — Cartógrafo del Cinturón de Kuiper (demo, 2026-12-18)",
        _ => "ARA 1455 — Kuiper Belt Mapper (demo, 2026-12-18)",
    };
    println!("{}", title);
    for m in &s.objects {
        println!(
            "- {:<10} a {:>7.2} AU  e {:.3}  i {:>5.2}°  q {:>6.2}  Q {:>7.2}  P {:>8.1} yr  {:<10}{}",
            m.name, m.a, m.e, m.i, m.q, m.big_q, m.period, m.class,
            m.resonance.map(|r| format!(" {}", r)).unwrap_or_default()
        );
    }
    let counts: Vec<String> = s.stats.iter().map(|c| format!("{} {}", c.count, c.class)).collect();
    println!("{} objects · {} · widest aphelion {}", s.count, counts.join(" · "), s.widest);
}

fn respond(stream: &mut std::net::TcpStream, code: &str, ctype: &str, body: &str) {
    let _ = write!(stream, "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        code, ctype, body.len(), body);
}

fn serve() {
    let listener = TcpListener::bind("127.0.0.1:14550").expect("bind 127.0.0.1:14550");
    println!("ARA 1455 Kuiper Belt Mapper at http://127.0.0.1:14550");
    for stream in listener.incoming() {
        let mut stream = match stream { Ok(s) => s, Err(_) => continue };
        let mut raw: Vec<u8> = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            let n = stream.read(&mut buf).unwrap_or(0);
            if n == 0 { break; }
            raw.extend_from_slice(&buf[..n]);
            let text = String::from_utf8_lossy(&raw);
            if let Some(pos) = text.find("\r\n\r\n") {
                let want: usize = text[..pos].lines()
                    .find_map(|l| l.to_lowercase().strip_prefix("content-length:")
                        .and_then(|v| v.trim().parse().ok()))
                    .unwrap_or(0);
                if raw.len() >= pos + 4 + want { break; }
            }
            if raw.len() > 1_000_000 { break; }
        }
        let req = String::from_utf8_lossy(&raw).to_string();
        let first = req.lines().next().unwrap_or("").to_string();
        if first.starts_with("GET /api/health") {
            respond(&mut stream, "200 OK", "application/json",
                "{\"ok\":true,\"agente\":\"ara1455\",\"porta\":14550}");
        } else if first.starts_with("GET /api/demo") {
            let s = map_objects(&demo_objects()).unwrap();
            respond(&mut stream, "200 OK", "application/json", &summary_json(&s));
        } else if first.starts_with("POST /api/map") {
            let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
            match parse_objects(body).and_then(|o| map_objects(&o)) {
                Ok(s) => respond(&mut stream, "200 OK", "application/json", &summary_json(&s)),
                Err(e) => respond(&mut stream, "400 Bad Request", "application/json",
                    &format!("{{\"error\":\"{}\"}}", e)),
            }
        } else if first.starts_with("GET / ") || first.starts_with("GET /index") {
            respond(&mut stream, "200 OK", "text/html; charset=utf-8", PAGE);
        } else {
            respond(&mut stream, "404 Not Found", "application/json", "{\"error\":\"not found\"}");
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let lang = args.windows(2).find(|w| w[0] == "--lang")
        .map(|w| w[1].as_str()).unwrap_or("en");
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => println!("ara1455 1.0.0"),
        "demo" => show(&map_objects(&demo_objects()).unwrap(), lang),
        "map" | "mapear" => {
            let path = args.get(1).expect("usage: ara1455 map exemplo/objetos.json");
            let raw = std::fs::read_to_string(path).expect("read example");
            let objects = parse_objects(&raw).expect("parse objects");
            show(&map_objects(&objects).expect("map"), lang);
        }
        "grafico" => {
            let out = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(out, chart_svg(&demo_objects())).expect("write chart");
            println!("wrote {}", out);
        }
        "serve" => serve(),
        _ => {
            eprintln!("commands: demo | map <file.json> | grafico [out.svg] | serve | --version [--lang en|pt|es]");
            std::process::exit(2);
        }
    }
}
