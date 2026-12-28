//! RANNA engine integrated in the app (same rules as pc-engine/engine.py,
//! the tested reference): Africa/Casablanca, calendar resolver
//! (overrides→holidays→exams→Ramadan→Friday→weekend→active), anthem
//! 07:55 Monday + last working day, missed bell logged, NEVER rung late
//! (90s grace), anti-duplicate. On ring, emits `ranna://ring`; the
//! frontend bridge plays sonal/voice/anthem from bundled assets.
use chrono::{DateTime, Datelike, NaiveDate, Timelike};
use chrono_tz::Africa::Casablanca;
use serde::Serialize;
use serde_json::Value;
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, Manager, State};

const GRACE: i64 = 90;
const ANTHEM_TIME: &str = "07:55";

#[derive(Default)]
struct Engine { enabled: bool, schedule: Option<Value>, fired: HashSet<String>, log: Vec<String> }
struct Shared(Mutex<Engine>);

fn now() -> DateTime<chrono_tz::Tz> { chrono::Utc::now().with_timezone(&Casablanca) }
fn schedule_path(app: &AppHandle) -> PathBuf {
    let dir = app.path().app_data_dir().unwrap_or_else(|_| PathBuf::from("."));
    let _ = std::fs::create_dir_all(&dir);
    dir.join("ranna-schedule.json")
}
fn d(s: &str) -> Option<NaiveDate> { NaiveDate::parse_from_str(s, "%Y-%m-%d").ok() }
fn in_range(day: NaiveDate, a: &Value, b: &Value) -> bool {
    match (a.as_str().and_then(d), b.as_str().and_then(d)) {
        (Some(x), Some(y)) => day >= x && day <= y, _ => false }
}
fn programme(sch: &Value, day: NaiveDate) -> String {
    let cal = &sch["calendar"];
    let key = day.format("%Y-%m-%d").to_string();
    if let Some(o) = cal["overrides"].get(&key).and_then(|v| v.as_str()) { return o.into(); }
    if cal["holidays"].as_array().map(|h| h.iter().any(|x| x.as_str() == Some(&key))).unwrap_or(false) {
        return "holiday".into(); }
    if in_range(day, &cal["examsStart"], &cal["examsEnd"]) { return "exams".into(); }
    let ramadan = in_range(day, &cal["ramadanStart"], &cal["ramadanEnd"]);
    match day.weekday() {
        chrono::Weekday::Fri => if ramadan && cal["fridayInRamadan"] == "ramadan" { "ramadan".into() } else { "friday".into() },
        chrono::Weekday::Sat => cal["saturdayProgramme"].as_str().unwrap_or("weekend").into(),
        chrono::Weekday::Sun => cal["sundayProgramme"].as_str().unwrap_or("holiday").into(),
        _ => if ramadan { "ramadan".into() } else { sch["activeTemplate"].as_str().unwrap_or("normal").into() },
    }
}
#[derive(Serialize, Clone)]
struct Ring { kind: String, name: String, event: String, lang_mode: String, anthem_version: String }

fn tick(app: &AppHandle, shared: &Shared) {
    let n = now(); let today = n.date_naive();
    let mut due: Vec<Ring> = vec![];
    {
        let mut e = shared.0.lock().unwrap();
        if !e.enabled { return; }
        let Some(sch) = e.schedule.clone() else { return };
        let prog = programme(&sch, today);
        let lang = sch["langMode"].as_str().unwrap_or("fr").to_string();
        let mut items: Vec<(String, Ring)> = vec![];
        // Anthem: Monday + last working day (Fri), not on holiday/silence.
        let wd = today.weekday();
        let anthem_day = (wd == chrono::Weekday::Mon && sch["anthem"]["monday"] != false)
            || (wd == chrono::Weekday::Fri && sch["anthem"]["lastDay"] != false);
        if sch["anthem"]["enabled"] != false && anthem_day && prog != "holiday" && prog != "silence" {
            items.push((ANTHEM_TIME.into(), Ring { kind: "anthem".into(), name: "Hymne national".into(),
                event: "anthem".into(), lang_mode: lang.clone(),
                anthem_version: sch["anthem"]["version"].as_str().unwrap_or("voix").into() }));
        }
        if let Some(bells) = sch["templates"][&prog].as_array() {
            for b in bells {
                if let Some(t) = b["time"].as_str() {
                    items.push((t.into(), Ring { kind: "bell".into(),
                        name: b["name"].as_str().unwrap_or("Sonnerie").into(),
                        event: b["event"].as_str().unwrap_or("").into(),
                        lang_mode: lang.clone(), anthem_version: String::new() }));
                }
            }
        }
        for (time, ring) in items {
            let Some((h, m)) = time.split_once(':') else { continue };
            let (Ok(h), Ok(m)) = (h.parse::<u32>(), m.parse::<u32>()) else { continue };
            let target = today.and_hms_opt(h, m, 0).unwrap();
            let delta = n.naive_local().signed_duration_since(target).num_seconds();
            let key = format!("{} {} {}", today, time, ring.event);
            if e.fired.contains(&key) { continue; }
            if (0..=GRACE).contains(&delta) {
                e.fired.insert(key); e.log.push(format!("🔔 {} {}", time, ring.name)); due.push(ring);
            } else if delta > GRACE {
                e.fired.insert(key); e.log.push(format!("⏭️ manquée (pas sonnée en retard) {} {}", time, ring.name));
            }
        }
        if e.log.len() > 200 { e.log.drain(..100); }
    }
    for r in due { let _ = app.emit("ranna://ring", r); }
}

#[tauri::command]
fn save_schedule(app: AppHandle, shared: State<Shared>, json: String) -> Result<(), String> {
    let v: Value = serde_json::from_str(&json).map_err(|e| e.to_string())?;
    std::fs::write(schedule_path(&app), &json).map_err(|e| e.to_string())?;
    shared.0.lock().unwrap().schedule = Some(v);
    Ok(())
}
#[tauri::command]
fn set_engine_enabled(shared: State<Shared>, enabled: bool) { shared.0.lock().unwrap().enabled = enabled; }
#[tauri::command]
fn engine_status(shared: State<Shared>) -> Value {
    let e = shared.0.lock().unwrap();
    serde_json::json!({"enabled": e.enabled, "hasSchedule": e.schedule.is_some(),
        "timezone": "Africa/Casablanca", "now": now().format("%Y-%m-%d %H:%M:%S").to_string(),
        "log": e.log.iter().rev().take(20).collect::<Vec<_>>()})
}
#[tauri::command]
fn test_bell(app: AppHandle) {
    let _ = app.emit("ranna://ring", Ring { kind: "bell".into(), name: "Sonnerie d'essai".into(),
        event: "entry".into(), lang_mode: "fr".into(), anthem_version: String::new() });
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default()
        .manage(Shared(Mutex::new(Engine { enabled: true, ..Default::default() })))
        .invoke_handler(tauri::generate_handler![save_schedule, set_engine_enabled, engine_status, test_bell])
        .setup(|app| {
            // Load persisted schedule; fall back to bundled sample.
            let shared = app.state::<Shared>();
            if let Ok(txt) = std::fs::read_to_string(schedule_path(app.handle())) {
                if let Ok(v) = serde_json::from_str::<Value>(&txt) {
                    shared.0.lock().unwrap().schedule = Some(v);
                }
            }
            let handle = app.handle().clone();
            std::thread::spawn(move || loop {
                tick(&handle, &handle.state::<Shared>());
                std::thread::sleep(std::time::Duration::from_secs(5));
            });
            Ok(())
        });
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    let builder = builder
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            if let Some(w) = app.get_webview_window("main") { let _ = w.show(); let _ = w.set_focus(); }
        }))
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent, Some(vec!["--autostart"])));
    builder.run(tauri::generate_context!()).expect("RANNA failed to start");
}
