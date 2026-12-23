//! A Model Context Protocol server over stdio (`kernship mcp`), so an AI assistant (Claude
//! Desktop, Claude Code, Codex CLI…) can look through the person's fonts: search them, read a
//! font's details, list libraries, sets and tags, and see what Library Health found.
//!
//! - Read only: state.json and catalog.json are read, never written, and nothing is switched
//!   on or off. The app saves by writing a temporary file and renaming it, so a read always sees
//!   a whole file; each call reads the files again, so answers follow the open app.
//! - It answers only when the person turned on Settings › General › AI Assistants.
//! - JSON-RPC 2.0, one message per line on stdin and stdout; anything else goes to stderr.
use crate::model::{FontFace, Source};
use crate::store::State;
use serde_json::{json, Map, Value};
use std::io::{BufRead, Write};

/// Protocol versions this server speaks, newest first.
pub const PROTOCOL_VERSIONS: [&str; 3] = ["2025-06-18", "2025-03-26", "2024-11-05"];

const INSTRUCTIONS: &str = "Kernship is the person's font manager on macOS. Start with kernship_overview. \
Use kernship_search_fonts to find fonts by name, family, designer or foundry, in the person's libraries and in the Google Fonts catalog; \
kernship_font reads one font in detail; kernship_collections lists libraries, sets and tags; kernship_health lists duplicates, \
conflicts and missing files. Everything is read only: to switch fonts on or off, or to clean up, tell the person what to do in Kernship.";

const NOT_ALLOWED: &str = "Kernship doesn't let AI assistants read it yet. In Kernship, open Settings › General › AI Assistants and turn on “Let AI assistants read Kernship”, then ask again.";

/// What the server reads: the app's data folder, or fixed data (tests).
pub enum Data {
    Folder(std::path::PathBuf),
    #[cfg_attr(not(test), allow(dead_code))]
    Fixed(Box<State>, Vec<crate::google::GFamily>),
}

impl Data {
    fn state(&self) -> Result<State, String> {
        match self {
            Data::Fixed(s, _) => Ok((**s).clone()),
            Data::Folder(dir) => {
                let text = std::fs::read_to_string(dir.join("state.json")).map_err(|_| "Kernship has no saved data yet.".to_string())?;
                let st: State = serde_json::from_str(&text).map_err(|_| "Kernship's data could not be read.".to_string())?;
                if st.prefs.mcp_enabled {
                    Ok(st)
                } else {
                    Err(NOT_ALLOWED.into())
                }
            }
        }
    }

    fn catalog(&self) -> Vec<crate::google::GFamily> {
        match self {
            Data::Fixed(_, c) => c.clone(),
            // the catalog the app keeps (never fetched from here)
            Data::Folder(dir) => std::fs::read_to_string(dir.join("catalog.json")).ok().and_then(|t| crate::google::parse_catalog(&t).ok()).unwrap_or_default(),
        }
    }
}

pub struct Server {
    data: Data,
    protocol: &'static str,
}

fn error(id: Value, code: i64, message: &str) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } })
}

fn tool(name: &str, title: &str, description: &str, properties: Value, required: &[&str]) -> Value {
    json!({
        "name": name,
        "title": title,
        "description": description,
        "inputSchema": { "type": "object", "properties": properties, "required": required, "additionalProperties": false },
        "annotations": { "title": title, "readOnlyHint": true, "destructiveHint": false, "idempotentHint": true, "openWorldHint": false }
    })
}

pub fn tools() -> Vec<Value> {
    vec![
        tool("kernship_overview", "Kernship overview", "Libraries, sets, tags and smart filters with their sizes; fonts in the libraries, how many are on, starred; the Google Fonts catalog; Library Health counts.", json!({}), &[]),
        tool(
            "kernship_search_fonts",
            "Search fonts",
            "Fonts whose name, family, designer or foundry contains every word of the query. `where`: library (the person's libraries, default), google (the Google Fonts catalog, by family) or all.",
            json!({
                "query": { "type": "string", "description": "Words to look for; empty lists everything (up to limit)." },
                "where": { "type": "string", "enum": ["library", "google", "all"] },
                "active_only": { "type": "boolean", "description": "Only library fonts that are switched on." },
                "limit": { "type": "integer", "minimum": 1, "maximum": 500, "description": "At most this many results (default 50)." }
            }),
            &["query"],
        ),
        tool("kernship_font", "Font details", "One library font by its PostScript name or id: names, version, designer, foundry, licence, file, whether it is on, starred, its sets and tags.", json!({
            "font": { "type": "string", "description": "PostScript name (e.g. Inter-Bold) or the id kernship_search_fonts gave." }
        }), &["font"]),
        tool("kernship_collections", "Libraries, sets and tags", "Every library with its nested sets, every tag, and the smart filters, each with its number of fonts. With fonts=true, the PostScript names in each set and tag.", json!({
            "fonts": { "type": "boolean" }
        }), &[]),
        tool("kernship_health", "Library Health", "The same font in more than one file (the copy Kernship would keep comes first), copies on at the same time, and library fonts whose file is gone. Library fonts only: fonts installed in macOS are not read here.", json!({}), &[]),
    ]
}

fn words(q: &str) -> Vec<String> {
    q.to_lowercase().split_whitespace().map(String::from).collect()
}

fn hit(f: &FontFace, w: &[String]) -> bool {
    let hay = format!("{} {} {} {} {}", f.full_name, f.family, f.ps_name, f.designer, f.manufacturer).to_lowercase();
    w.iter().all(|x| hay.contains(x))
}

fn library_name(st: &State, f: &FontFace) -> String {
    match &f.source {
        Source::Library(id) => st.libraries.iter().find(|l| &l.id == id).map(|l| l.name.clone()).unwrap_or_default(),
        Source::Google => "Google Fonts".into(),
        Source::System => "macOS".into(),
    }
}

fn font_summary(st: &State, f: &FontFace) -> Value {
    json!({
        "id": f.id, "name": f.display_name(), "family": f.family, "style": f.style, "postscript_name": f.ps_name,
        "library": library_name(st, f), "active": st.active.contains_key(&f.id), "starred": st.starred.contains(&f.id),
    })
}

fn run(name: &str, args: &Map<String, Value>, st: &State, catalog: &[crate::google::GFamily]) -> Result<Value, String> {
    let fonts = &st.library_fonts;
    match name {
        "kernship_overview" => {
            let health = crate::health::analyse(fonts, |f| st.active.contains_key(&f.id), |_| true, |p| p.exists());
            Ok(json!({
                "libraries": st.libraries.iter().map(|l| json!({ "name": l.name, "fonts": fonts.iter().filter(|f| f.source == Source::Library(l.id.clone())).count(), "sets": l.collections.len() })).collect::<Vec<_>>(),
                "tags": st.tags.iter().map(|t| json!({ "name": t.name, "fonts": t.font_ids.len() })).collect::<Vec<_>>(),
                "smart_filters": st.smart_filters.iter().map(|s| s.name.clone()).collect::<Vec<_>>(),
                "library_fonts": fonts.len(),
                "active": st.active.len(),
                "starred": st.starred.len(),
                "google_fonts": { "families": catalog.len(), "styles": catalog.iter().map(|g| g.variants.len()).sum::<usize>() },
                "health": { "duplicates": health.duplicates.len(), "conflicts": health.conflicts.len(), "missing_files": health.missing.len() },
            }))
        }
        "kernship_search_fonts" => {
            let q = words(args.get("query").and_then(Value::as_str).unwrap_or(""));
            let place = args.get("where").and_then(Value::as_str).unwrap_or("library");
            if !["library", "google", "all"].contains(&place) {
                return Err("`where` is library, google or all.".into());
            }
            let active_only = args.get("active_only").and_then(Value::as_bool).unwrap_or(false);
            let limit = args.get("limit").and_then(Value::as_u64).unwrap_or(50).clamp(1, 500) as usize;
            let mut library: Vec<Value> = Vec::new();
            let mut found = 0;
            if place != "google" {
                for f in fonts.iter().filter(|f| !f.icon_font && hit(f, &q) && (!active_only || st.active.contains_key(&f.id))) {
                    found += 1;
                    if library.len() < limit {
                        library.push(font_summary(st, f));
                    }
                }
            }
            let mut google: Vec<Value> = Vec::new();
            let mut gfound = 0;
            if place != "library" && !active_only {
                for g in catalog.iter().filter(|g| {
                    let hay = format!("{} {} {}", g.family, g.category, g.designers.join(" ")).to_lowercase();
                    q.iter().all(|x| hay.contains(x))
                }) {
                    gfound += 1;
                    if google.len() < limit {
                        google.push(json!({ "family": g.family, "category": g.category, "designers": g.designers, "styles": g.variants.len(), "variable": g.variable, "scripts": g.subsets }));
                    }
                }
            }
            Ok(json!({ "library": { "found": found, "shown": library.len(), "fonts": library }, "google_fonts": { "found": gfound, "shown": google.len(), "families": google } }))
        }
        "kernship_font" => {
            let key = args.get("font").and_then(Value::as_str).ok_or("Give `font`: a PostScript name or id.")?;
            let f = fonts.iter().find(|f| f.id == key).or_else(|| fonts.iter().find(|f| f.ps_name.eq_ignore_ascii_case(key))).ok_or_else(|| format!("No library font is called {key}."))?;
            let sets: Vec<String> = st.libraries.iter().flat_map(|l| l.collections.iter().filter(|c| c.font_ids.contains(&f.id)).map(|c| c.name.clone())).collect();
            let tags: Vec<String> = st.tags.iter().filter(|t| t.font_ids.contains(&f.id)).map(|t| t.name.clone()).collect();
            let mut v = font_summary(st, f);
            if let Some(o) = v.as_object_mut() {
                o.insert("version".into(), json!(crate::health::version_text(&f.version)));
                o.insert("designer".into(), json!(f.designer));
                o.insert("foundry".into(), json!(f.manufacturer));
                o.insert("license".into(), json!(f.license));
                o.insert("weight".into(), json!(f.weight));
                o.insert("italic".into(), json!(f.italic));
                o.insert("variable".into(), json!(f.variable));
                o.insert("glyphs".into(), json!(f.glyph_count));
                o.insert("file".into(), json!(f.path));
                o.insert("sets".into(), json!(sets));
                o.insert("tags".into(), json!(tags));
            }
            Ok(v)
        }
        "kernship_collections" => {
            let with_fonts = args.get("fonts").and_then(Value::as_bool).unwrap_or(false);
            let names = |ids: &[String]| -> Value {
                if with_fonts {
                    json!(ids.iter().filter_map(|id| fonts.iter().find(|f| &f.id == id).map(|f| f.ps_name.clone())).collect::<Vec<_>>())
                } else {
                    Value::Null
                }
            };
            Ok(json!({
                "libraries": st.libraries.iter().map(|l| json!({
                    "name": l.name,
                    "sets": l.collections.iter().map(|c| {
                        let parent = c.parent.as_ref().and_then(|p| l.collections.iter().find(|x| &x.id == p)).map(|x| x.name.clone());
                        json!({ "name": c.name, "inside": parent, "fonts": c.font_ids.len(), "postscript_names": names(&c.font_ids) })
                    }).collect::<Vec<_>>(),
                })).collect::<Vec<_>>(),
                "tags": st.tags.iter().map(|t| json!({ "name": t.name, "fonts": t.font_ids.len(), "postscript_names": names(&t.font_ids) })).collect::<Vec<_>>(),
                "smart_filters": st.smart_filters.iter().map(|s| s.name.clone()).collect::<Vec<_>>(),
            }))
        }
        "kernship_health" => {
            let r = crate::health::analyse(fonts, |f| st.active.contains_key(&f.id), |_| true, |p| p.exists());
            let copy = |i: usize| {
                let f = &fonts[i];
                json!({ "name": f.display_name(), "version": crate::health::version_text(&f.version), "library": library_name(st, f), "file": f.path, "active": st.active.contains_key(&f.id) })
            };
            Ok(json!({
                "duplicates": r.duplicates.iter().map(|d| json!({ "postscript_name": d.ps_name, "copies": d.copies.iter().map(|&i| copy(i)).collect::<Vec<_>>() })).collect::<Vec<_>>(),
                "conflicts": r.conflicts.iter().map(|g| g.iter().map(|&i| copy(i)).collect::<Vec<_>>()).collect::<Vec<_>>(),
                "missing_files": r.missing.iter().map(|&i| copy(i)).collect::<Vec<_>>(),
            }))
        }
        other => Err(format!("Unknown tool: {other}")),
    }
}

impl Server {
    pub fn new(data: Data) -> Server {
        Server { data, protocol: PROTOCOL_VERSIONS[0] }
    }

    /// One incoming message: the response to send, or None for a notification.
    pub fn handle(&mut self, msg: &Value) -> Option<Value> {
        let id = msg.get("id").cloned();
        let Some(method) = msg.get("method").and_then(Value::as_str) else {
            return id.filter(|_| msg.get("result").is_none() && msg.get("error").is_none()).map(|id| error(id, -32600, "Invalid request: no method"));
        };
        let id = id?;
        let params = msg.get("params").cloned().unwrap_or(Value::Null);
        let result = match method {
            "initialize" => {
                let asked = params.get("protocolVersion").and_then(Value::as_str).unwrap_or("");
                self.protocol = PROTOCOL_VERSIONS.iter().find(|v| **v == asked).copied().unwrap_or(PROTOCOL_VERSIONS[0]);
                Ok(json!({
                    "protocolVersion": self.protocol,
                    "capabilities": { "tools": { "listChanged": false } },
                    "serverInfo": { "name": "kernship", "title": "Kernship", "version": env!("CARGO_PKG_VERSION") },
                    "instructions": INSTRUCTIONS,
                }))
            }
            "ping" => Ok(json!({})),
            "tools/list" => Ok(json!({ "tools": tools() })),
            "tools/call" => self.call(&params),
            "resources/list" => Ok(json!({ "resources": [] })),
            "prompts/list" => Ok(json!({ "prompts": [] })),
            other => Err((-32601, format!("Method not found: {other}"))),
        };
        Some(match result {
            Ok(r) => json!({ "jsonrpc": "2.0", "id": id, "result": r }),
            Err((code, m)) => error(id, code, &m),
        })
    }

    /// Problems with the arguments or the data come back as a tool result with `isError`, so
    /// the model can read them; only an unknown tool is a protocol error.
    fn call(&mut self, params: &Value) -> Result<Value, (i64, String)> {
        let name = params.get("name").and_then(Value::as_str).ok_or((-32602, "Missing tool name".to_string()))?;
        if !tools().iter().any(|t| t["name"] == name) {
            return Err((-32602, format!("Unknown tool: {name}")));
        }
        let empty = Map::new();
        let args = params.get("arguments").and_then(Value::as_object).unwrap_or(&empty);
        let outcome = self.data.state().and_then(|st| run(name, args, &st, &self.data.catalog()));
        Ok(match outcome {
            Ok(v) => json!({ "content": [{ "type": "text", "text": v.to_string() }], "structuredContent": v, "isError": false }),
            Err(m) => json!({ "content": [{ "type": "text", "text": m }], "isError": true }),
        })
    }
}

/// Serves one client on stdin and stdout until stdin closes.
pub fn serve_stdio(data: Data) -> std::io::Result<()> {
    let mut server = Server::new(data);
    let stdin = std::io::stdin();
    let mut out = std::io::stdout().lock();
    for line in stdin.lock().lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        let replies: Vec<Value> = match serde_json::from_str::<Value>(&line) {
            Ok(Value::Array(batch)) => batch.iter().filter_map(|m| server.handle(m)).collect(),
            Ok(msg) => server.handle(&msg).into_iter().collect(),
            Err(e) => vec![error(Value::Null, -32700, &format!("Parse error: {e}"))],
        };
        for r in replies {
            serde_json::to_writer(&mut out, &r)?;
            out.write_all(b"\n")?;
            out.flush()?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Library, Tag};

    fn face(id: &str, ps: &str, lib: &str) -> FontFace {
        let mut f: FontFace = serde_json::from_str(r#"{"id":"","family":"","style":"","full_name":"","ps_name":"","path":null,"index":0,"weight":400,"italic":false,"source":"System","category":"SansSerif","gf_variant":null,"version":"Version 1.000","designer":"","copyright":"","license":"","manufacturer":"","glyph_count":0,"monospaced":false,"icon_font":false,"variable":false,"popularity":0,"date_added":""}"#).unwrap();
        f.id = id.into();
        f.ps_name = ps.into();
        f.family = ps.split('-').next().unwrap().into();
        f.full_name = ps.replace('-', " ");
        f.source = Source::Library(lib.into());
        f
    }

    fn server() -> Server {
        let mut st = State::default();
        st.libraries = vec![Library { id: "L".into(), name: "Studio".into(), location: "/tmp/none".into(), collections: vec![], expanded: false }];
        st.library_fonts = vec![face("a", "Inter-Regular", "L"), face("b", "Inter-Bold", "L"), face("c", "Lora-Regular", "L")];
        st.tags = vec![Tag { id: "t".into(), name: "Web".into(), font_ids: vec!["a".into()] }];
        st.active.insert("b".into(), crate::model::ActiveEntry { path: "/tmp/none".into(), by: crate::model::ActivatedBy::Manual });
        Server::new(Data::Fixed(Box::new(st), vec![]))
    }

    fn call(s: &mut Server, name: &str, args: Value) -> Value {
        s.handle(&json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": name, "arguments": args } })).unwrap()["result"].clone()
    }

    #[test]
    fn handshake_and_read_only_tools() {
        let mut s = server();
        let init = s.handle(&json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": { "protocolVersion": "2025-06-18" } })).unwrap();
        assert_eq!(init["result"]["serverInfo"]["name"], "kernship");
        assert!(s.handle(&json!({ "jsonrpc": "2.0", "method": "notifications/initialized" })).is_none());
        let list = s.handle(&json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/list" })).unwrap();
        for t in list["result"]["tools"].as_array().unwrap() {
            assert_eq!(t["annotations"]["readOnlyHint"], true);
        }
    }

    #[test]
    fn searches_and_reads_fonts() {
        let mut s = server();
        let r = call(&mut s, "kernship_search_fonts", json!({ "query": "inter" }));
        assert_eq!(r["structuredContent"]["library"]["found"], 2);
        let r = call(&mut s, "kernship_search_fonts", json!({ "query": "inter", "active_only": true }));
        assert_eq!(r["structuredContent"]["library"]["fonts"][0]["postscript_name"], "Inter-Bold");
        let r = call(&mut s, "kernship_font", json!({ "font": "inter-regular" }));
        assert_eq!(r["structuredContent"]["tags"][0], "Web");
        assert_eq!(r["structuredContent"]["version"], "1.000");
        let r = call(&mut s, "kernship_font", json!({ "font": "Nope" }));
        assert_eq!(r["isError"], true);
        let r = call(&mut s, "kernship_overview", json!({}));
        assert_eq!(r["structuredContent"]["library_fonts"], 3);
        assert_eq!(r["structuredContent"]["active"], 1);
    }
}
