//! Apply / Verify / Revert. Every change is logged as "target : old -> new".
//! Originals are recorded once in C:\ProgramData\Win10Tweaks\state.json (same format as the PowerShell kit).
use crate::catalog::*;
use crate::problem::{self, Problem};
use crate::sys::{self, Cur};
use serde_json::{json, Map, Value};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lvl {
    Info,
    Set,
    Skip,
    Warn,
    Error,
    Pass,
    Fail,
}

impl Lvl {
    pub fn tag(self) -> &'static str {
        match self {
            Lvl::Info => "INFO",
            Lvl::Set => "SET",
            Lvl::Skip => "SKIP",
            Lvl::Warn => "WARN",
            Lvl::Error => "ERROR",
            Lvl::Pass => "PASS",
            Lvl::Fail => "FAIL",
        }
    }
}

pub enum Msg {
    Line(Lvl, String, Option<String>),
    Done(String),
    /// Shown as a beginner-mode dialog after Apply (and Restore update kill).
    Summary(ApplySummary),
}

#[derive(Clone, Debug)]
pub struct ApplySummary {
    pub title: String,
    pub set: usize,
    pub skip: usize,
    pub errors: usize,
    pub problems: Vec<Problem>,
    /// Footer after the counts. None = the usual "reboot, then Verify" line.
    pub next: Option<String>,
}

/// Shown at the top of the on-screen log in Beginner mode, and written once at the start of Apply.
pub const LOG_LEGEND: &str = "'Access denied' followed by SET means Windows resisted and the app handled it. Only red ERROR lines need attention.";

/// Kept for callers that only need the plain sentence (the summary and log now use `Problem`).
pub fn plain_error(text: &str) -> String {
    Problem::from_line(text).plain
}

#[derive(Clone, Copy, Default)]
pub struct Opts {
    pub policy_only: bool,
    pub keep_m365: bool,
    pub restore_point: bool,
    pub force_cleanup: bool,
    /// Optional Explorer restart after Apply, for taskbar/Explorer tweaks. Off by default.
    pub restart_explorer: bool,
}

pub struct Log {
    tx: Sender<Msg>,
    file: Option<std::fs::File>,
    pub errors: usize,
    pub sets: usize,
    pub skips: usize,
    pub problems: Vec<Problem>,
    pub counts: [usize; 3], // pass, fail, warn
}

pub fn root_dir() -> PathBuf {
    PathBuf::from(std::env::var("ProgramData").unwrap_or_else(|_| r"C:\ProgramData".into())).join("Win10Tweaks")
}

impl Log {
    pub fn new(tx: Sender<Msg>, name: &str) -> Self {
        let dir = root_dir().join("Logs");
        let _ = std::fs::create_dir_all(&dir);
        let ts = chrono::Local::now().format("%Y%m%d-%H%M%S");
        let file = std::fs::File::create(dir.join(format!("GUI-{name}-{ts}.log"))).ok();
        Log { tx, file, errors: 0, sets: 0, skips: 0, problems: vec![], counts: [0; 3] }
    }
    pub fn w(&mut self, l: Lvl, s: impl Into<String>) {
        self.w_detail(l, s, None);
    }
    pub fn w_detail(&mut self, l: Lvl, s: impl Into<String>, detail: Option<String>) {
        let s = s.into();
        if l == Lvl::Error {
            self.push_problem(Problem::from_line(&s));
            return;
        }
        match l {
            Lvl::Set => self.sets += 1,
            Lvl::Skip => self.skips += 1,
            Lvl::Pass => self.counts[0] += 1,
            Lvl::Fail => self.counts[1] += 1,
            _ => {}
        }
        self.emit(l, s, detail);
    }
    /// Record a real problem with the tweak and the item named in plain words (also used as the log line).
    pub fn error(&mut self, cat: Cat, item: &str, action: &str, raw: impl ToString) {
        self.push_problem(Problem::format(cat, item, action, &raw.to_string()));
    }
    pub fn error_opt(&mut self, cat: Option<Cat>, item: &str, action: &str, raw: impl ToString) {
        self.push_problem(Problem::format_opt(cat, item, action, &raw.to_string()));
    }
    fn push_problem(&mut self, p: Problem) {
        self.errors += 1;
        let line = p.plain.clone();
        let detail = if p.tech.is_empty() || p.tech == p.plain { None } else { Some(p.tech.clone()) };
        self.problems.push(p);
        self.emit(Lvl::Error, line, detail);
    }
    fn emit(&mut self, l: Lvl, s: String, detail: Option<String>) {
        if let Some(f) = self.file.as_mut() {
            let extra = detail.as_deref().map(|d| format!("  [{d}]")).unwrap_or_default();
            let _ = writeln!(f, "{} [{}] {}{}", chrono::Local::now().format("%Y-%m-%d %H:%M:%S"), l.tag(), s, extra);
        }
        let _ = self.tx.send(Msg::Line(l, s, detail));
    }
    /// Written to the log file only (not the on-screen log), e.g. per-file detail in Beginner mode.
    pub fn file_only(&mut self, l: Lvl, s: impl Into<String>) {
        if let Some(f) = self.file.as_mut() {
            let _ = writeln!(f, "{} [{}] {}", chrono::Local::now().format("%Y-%m-%d %H:%M:%S"), l.tag(), s.into());
        }
    }
    pub(crate) fn warn_v(&mut self, s: impl Into<String>) {
        self.counts[2] += 1;
        self.w(Lvl::Warn, s);
    }
    pub fn done(&self, s: impl Into<String>) {
        let _ = self.tx.send(Msg::Done(s.into()));
    }
    pub fn emit_summary(&self, title: impl Into<String>) {
        self.emit_summary_ex(title, None);
    }
    pub fn emit_summary_ex(&self, title: impl Into<String>, next: Option<String>) {
        let _ = self.tx.send(Msg::Summary(ApplySummary {
            title: title.into(),
            set: self.sets,
            skip: self.skips,
            errors: self.errors,
            problems: self.problems.clone(),
            next,
        }));
    }
}

/// One-shot icon cache rebuild. Not a tweak: no state.json, no Verify/Revert, not part of Apply all.
pub fn rebuild_icon_cache(log: &mut Log) {
    let (dir, warn) = sys::icon_cache_dir();
    log.w(Lvl::Info, format!("Rebuilding the icon cache in {}", dir.display()));
    if let Some(w) = warn {
        log.w(Lvl::Warn, w);
    }
    // Stop Explorer first so iconcache files are less likely to be locked, then delete, then start it again.
    let _ = sys::run("taskkill.exe", &["/F", "/IM", "explorer.exe"]);
    std::thread::sleep(std::time::Duration::from_millis(400));
    let result = crate::iconcache::delete_icon_cache_files(&dir);
    if result.dir_missing {
        log.w(Lvl::Warn, format!("Folder not found: {}. Explorer will still be started.", dir.display()));
    }
    for name in &result.deleted_names {
        log.w(Lvl::Set, format!("{name} : present -> deleted"));
    }
    for (name, reason) in &result.skipped {
        log.w(Lvl::Skip, format!("{name} : in use or could not be deleted ({reason}); left in place"));
    }
    log.w(
        Lvl::Info,
        format!(
            "Deleted {} iconcache file(s); skipped {} (in use or not removable).",
            result.deleted,
            result.skipped.len()
        ),
    );
    match sys::start_explorer() {
        Ok(()) => log.w(Lvl::Set, "Explorer : running -> restarted"),
        Err(e) => log.error_opt(None, "Explorer", "couldn't restart", e),
    }
    log.emit_summary_ex("Rebuild icon cache finished", Some(crate::iconcache::NEXT_STEPS.to_string()));
    log.done(format!(
        "Rebuild icon cache: {} deleted, {} skipped",
        result.deleted,
        result.skipped.len()
    ));
}

// ---------------- state.json ----------------
fn state_path() -> PathBuf {
    root_dir().join("state.json")
}

pub fn load_state() -> Map<String, Value> {
    let Ok(raw) = std::fs::read_to_string(state_path()) else { return Map::new() };
    let raw = raw.trim_start_matches('\u{feff}');
    match serde_json::from_str::<Value>(raw) {
        Ok(Value::Object(m)) => m,
        _ => Map::new(),
    }
}

pub(crate) fn save_state(m: &Map<String, Value>) {
    let _ = std::fs::create_dir_all(root_dir());
    if let Ok(s) = serde_json::to_string_pretty(&Value::Object(m.clone())) {
        let _ = std::fs::write(state_path(), s);
    }
}

pub(crate) fn record_once(id: &str, mut data: Map<String, Value>) {
    let mut st = load_state();
    if st.contains_key(id) {
        return;
    }
    data.insert("RecordedAt".into(), json!(chrono::Local::now().format("%Y-%m-%dT%H:%M:%S").to_string()));
    st.insert(id.into(), Value::Object(data));
    save_state(&st);
}

pub(crate) fn forget(id: &str) {
    let mut st = load_state();
    if st.remove(id).is_some() {
        save_state(&st);
    }
}

pub(crate) fn obj(v: Value) -> Map<String, Value> {
    match v {
        Value::Object(m) => m,
        _ => Map::new(),
    }
}

// ---------------- registry ----------------
pub(crate) fn matches(cur: &Cur, v: Val) -> bool {
    match (cur, v) {
        (Cur::D(a), Val::D(b)) => *a == b,
        (Cur::S(a), Val::S(b)) => a == b,
        _ => false,
    }
}

pub(crate) fn set_reg(log: &mut Log, it: &RegItem) {
    let target = format!("{}\\{}", it.path, it.name);
    if it.min_build > 0 && sys::os_build() < it.min_build {
        log.w(Lvl::Skip, format!("{target} is for Windows 11 (build {}+); skipped on this PC (build {})", it.min_build, sys::os_build()));
        return;
    }
    let cur = sys::reg_get(it.path, it.name);
    if matches(&cur, it.val) {
        log.w(Lvl::Skip, format!("{target} already = {} ({})", it.val.text(), it.val.kind()));
        return;
    }
    let (existed, kind, value) = match &cur {
        Cur::Absent => (false, Value::Null, Value::Null),
        Cur::D(v) => (true, json!("DWord"), json!(v)),
        Cur::S(s) => (true, json!("String"), json!(s)),
        Cur::Other(k) => (true, json!(k), Value::Null),
    };
    record_once(
        &format!("REG|{}|{}", it.path, it.name),
        obj(json!({"Category": it.cat.id(), "Kind": "Registry", "Path": it.path, "Name": it.name,
                   "Existed": existed, "ValueKind": kind, "Value": value})),
    );
    let r = match it.val {
        Val::D(v) => sys::reg_set_dword(it.path, it.name, v),
        Val::S(s) => sys::reg_set_string(it.path, it.name, s),
    };
    match r {
        Ok(()) => log.w(Lvl::Set, format!("{target} : {} -> {} ({})", cur.show(), it.val.text(), it.val.kind())),
        Err(e) => {
            if let Some((pp, pn)) = it.covered_by {
                let policy = REG.iter().find(|i| i.path == pp && i.name == pn);
                let desired = policy.map(|i| i.val);
                let cur_pol = sys::reg_get(pp, pn);
                if desired.is_some_and(|v| matches(&cur_pol, v)) {
                    let why = if it.name == "ShellFeedsTaskbarViewMode" {
                        "Windows locks this setting; the policy above already turns News and interests off"
                    } else {
                        "Windows locks this setting; the policy above already applies the change"
                    };
                    log.w(Lvl::Skip, format!("{target} : {why}"));
                    return;
                }
            }
            log.error(it.cat, &target, "couldn't write", &e);
        }
    }
}

fn apply_reg(log: &mut Log, cat: Cat) {
    apply_reg_mode(log, cat, false);
}

fn apply_reg_mode(log: &mut Log, cat: Cat, policy_only: bool) {
    for it in REG.iter().filter(|i| i.cat == cat && !(policy_only && i.level == Level::Hard)) {
        set_reg(log, it);
    }
}

// ---------------- services ----------------
fn svc_key(name: &str) -> String {
    format!(r"HKLM:\SYSTEM\CurrentControlSet\Services\{name}")
}

fn svc_start(name: &str) -> Option<u32> {
    if !sys::key_exists(&svc_key(name)) {
        return None;
    }
    match sys::reg_get(&svc_key(name), "Start") {
        Cur::D(v) => Some(v),
        _ => None,
    }
}

fn set_service(log: &mut Log, name: &str, start: u32, delayed: Option<u32>, stop: bool, force: bool) {
    let target = format!("Service {name} (Start)");
    let Some(cur) = svc_start(name) else {
        log.w(Lvl::Skip, format!("Service {name} not present"));
        return;
    };
    // Kill mode: take the service KEY (never the binary) so WaaSMedic can't be re-enabled behind our back.
    if force && start == 4 && LOCK_SERVICES.contains(&name) {
        lock_service_key(log, name, true);
    }
    if cur == start {
        log.w(Lvl::Skip, format!("{target} already = {start}"));
    } else {
        let d = match sys::reg_get(&svc_key(name), "DelayedAutostart") {
            Cur::D(v) => json!(v),
            _ => Value::Null,
        };
        record_once(&format!("SVC|{name}"), obj(json!({"Category": "Updates", "Kind": "Service", "Name": name, "Start": cur, "DelayedAutostart": d})));
        let mode = match (start, delayed) {
            (2, Some(1)) => "delayed-auto",
            (2, _) => "auto",
            (3, _) => "demand",
            _ => "disabled",
        };
        let (ok, out) = sys::run("sc.exe", &["config", name, "start=", mode]);
        let scm_ok = ok && svc_start(name) == Some(start);
        if scm_ok {
            log.w(Lvl::Set, format!("{target} : {cur} -> {start} ({mode}) via SCM"));
        } else {
            let scm = if ok {
                format!("sc.exe reported success but Start is still {:?}", svc_start(name))
            } else {
                out.lines().last().unwrap_or("").to_string()
            };
            let mut r = sys::reg_set_dword(&svc_key(name), "Start", start);
            if r.is_err() && force {
                log.w(Lvl::Info, format!("{target} : SCM and registry refused ({scm}); taking ownership of the service registry key (not the binary)"));
                if lock_service_key(log, name, false) {
                    r = sys::reg_set_dword(&svc_key(name), "Start", start);
                }
            }
            match r {
                Ok(()) => {
                    if let Some(dv) = delayed {
                        let _ = sys::reg_set_dword(&svc_key(name), "DelayedAutostart", dv);
                    }
                    log.w_detail(Lvl::Set, format!("{target} : {cur} -> {start} via registry (Windows protects this service — normal; takes effect after reboot)"), Some(format!("SCM refused: {scm}")));
                }
                Err(e) if force => log.error(Cat::Updates, name, "couldn't change the start type of", &e),
                Err(e) => log.w(Lvl::Warn, format!("{target} : Windows refused the change ({e})")),
            }
        }
    }
    if stop {
        let (ok, out) = sys::ps(&format!(
            "$s=Get-Service -Name {n} -ErrorAction SilentlyContinue; if($s -and $s.Status -ne 'Stopped'){{ $o=$s.Status; Stop-Service -Name {n} -Force; \"$o\" }}",
            n = sys::ps_quote(name)
        ));
        if ok && !out.is_empty() {
            log.w(Lvl::Set, format!("Service {name} : {out} -> Stopped"));
        } else if !ok {
            log.w(Lvl::Warn, format!("Service {name} : could not stop now ({}); Start=4 keeps it down after reboot", out.lines().next().unwrap_or("")));
        }
    }
}

/// Splits "O:..G:..D:<flags>(aces)" into (dacl flags, aces).
fn dacl_parts(sddl: &str) -> (String, String) {
    let Some(i) = sddl.find("D:") else { return (String::new(), String::new()) };
    let d = &sddl[i + 2..];
    let d = d.split("S:").next().unwrap_or(d);
    let j = d.find('(').unwrap_or(d.len());
    (d[..j].to_string(), d[j..].to_string())
}

/// Prefer the Win32 ACE walk (correct for the `DC` alias); fall back to the string parser.
fn lock_in_place(sd: &str) -> bool {
    match sys::lock_sddl_ok_win(sd) {
        Ok(v) => v,
        Err(_) => lock_sddl_ok(sd),
    }
}

/// Drop our deny-SYSTEM-SetValue ACEs and the Administrators-Full ACE so we can rewrite a canonical DACL.
fn strip_our_lock_aces(aces: &str) -> String {
    let mut out = String::new();
    for ace in aces.split('(').skip(1) {
        let body = ace.split(')').next().unwrap_or(ace);
        let mut parts = body.splitn(6, ';');
        let typ = parts.next().unwrap_or("");
        let _flags = parts.next();
        let _rights = parts.next();
        let _og = parts.next();
        let _ig = parts.next();
        let sid = parts.next().unwrap_or("").trim();
        let syn = format!("O:BAG:SYD:({body})");
        if typ.eq_ignore_ascii_case("D") && sddl_has_system_setvalue_deny(&syn) && (sid.eq_ignore_ascii_case("SY") || sid.eq_ignore_ascii_case("S-1-5-18")) {
            continue;
        }
        if typ.eq_ignore_ascii_case("A") && (sid.eq_ignore_ascii_case("BA") || sid.eq_ignore_ascii_case("S-1-5-32-544")) && (body.contains(";;KA;;;") || body.to_ascii_uppercase().contains("KA;;;BA") || body.to_ascii_uppercase().contains("KA;;;S-1-5-32-544")) {
            continue;
        }
        out.push('(');
        out.push_str(body);
        out.push(')');
    }
    out
}

/// Owner -> BUILTIN\Administrators and Administrators FullControl on HKLM\...\Services\<name>.
/// With `deny_system` (LOCK_SERVICES) also deny SYSTEM "Set Value" on that one key so WaaSMedic/servicing can't write
/// Start back. SYSTEM keeps read access, so the service manager still reads the config. Original owner+SDDL -> state.json
/// only the first time, and never if the current SDDL is already our lock.
fn lock_service_key(log: &mut Log, name: &str, deny_system: bool) -> bool {
    let k = svc_key(name);
    let cur = match sys::key_sddl(&k) {
        Ok(v) => v,
        Err(e) => {
            log.error(Cat::Updates, name, "couldn't read permissions for", &e);
            return false;
        }
    };
    let (flags, aces) = dacl_parts(&cur);
    let already = deny_system && lock_in_place(&cur);
    if already && sddl_system_setvalue_deny_count(&cur) <= 1 {
        log.w(Lvl::Skip, format!("{k} ACL already taken (owner Administrators, SYSTEM Set Value denied)"));
        return true;
    }
    if !deny_system && sddl_owner_is_admins(&cur) {
        log.w(Lvl::Skip, format!("{k} ACL already taken (owner Administrators)"));
        return true;
    }
    let id = format!("ACL|{k}");
    let had_original = load_state().contains_key(&id);
    // Never record a lock SDDL as the "original" (that would make Revert re-apply the lock).
    if !already && !lock_in_place(&cur) {
        record_once(&id, obj(json!({"Category": "Updates", "Kind": "KeyAcl", "Path": k, "Sddl": cur})));
    }
    let recorded_now = !had_original && load_state().contains_key(&id);
    let rest = strip_our_lock_aces(&aces);
    let dacl = format!("D:{flags}{}{ADMIN_FULL_ACE}{rest}", if deny_system { LOCK_DENY_ACE } else { "" });
    let owner = cur.split("G:").next().unwrap_or("").to_string();
    match sys::take_key(&k, &dacl) {
        Ok(()) => {
            let rec = if recorded_now {
                "original SDDL recorded for Revert"
            } else if had_original {
                "original already on file; not overwritten"
            } else {
                "already a lock ACL; not recorded as the original"
            };
            let why = if already && sddl_system_setvalue_deny_count(&cur) > 1 {
                format!("{k} ACL : duplicate SYSTEM deny ACE removed; DACL left canonical ({rec})")
            } else {
                format!("{k} ACL : {owner} -> O:BA; DACL + {ADMIN_FULL_ACE}{} ({rec})", if deny_system { format!(" + {LOCK_DENY_ACE} [SYSTEM may read, not write]") } else { String::new() })
            };
            log.w(Lvl::Set, why);
            true
        }
        Err(e) => {
            log.error(Cat::Updates, name, "couldn't take ownership of", &e);
            false
        }
    }
}

fn restore_acls(log: &mut Log) {
    let st = load_state();
    for (id, e) in st.iter().filter(|(k, _)| k.starts_with("ACL|")) {
        let (p, sd) = (e["Path"].as_str().unwrap_or(""), e["Sddl"].as_str().unwrap_or(""));
        if p.is_empty() || sd.is_empty() {
            forget(id);
            continue;
        }
        let (target, note) = if lock_in_place(sd) || lock_sddl_ok(sd) {
            log.w(Lvl::Warn, format!("{p} : recorded original is already the lock ACL (a second Apply must not have overwritten state.json — record-once keeps the first value; this is a defensive fallback). Restoring a standard SYSTEM-owned service-key DACL."));
            (STOCK_SERVICE_KEY_SDDL, " [stock service ACL; recorded original was already the lock]")
        } else {
            (sd, " [original owner + permissions restored]")
        };
        let now = sys::key_sddl(p).unwrap_or_default();
        match sys::restore_key(p, target) {
            Ok(()) => {
                log.w(Lvl::Set, format!("{p} ACL : {now} -> {target}{note}"));
                forget(id);
            }
            Err(x) => log.error(Cat::Updates, p, "couldn't restore permissions for", &format!("{x}; original kept in state.json: {sd}")),
        }
    }
}

// ---------------- run one command as SYSTEM (temporary task, deleted right after) ----------------
fn run_as_system(exe: &str, args: &str) -> (bool, String) {
    let script = format!(
        "$n='Win10Tweaks-SysHelper'; $tp='\\Win10Tweaks\\'; \
         $a=New-ScheduledTaskAction -Execute {e} -Argument {a}; \
         $p=New-ScheduledTaskPrincipal -UserId 'NT AUTHORITY\\SYSTEM' -LogonType ServiceAccount -RunLevel Highest; \
         Register-ScheduledTask -TaskName $n -TaskPath $tp -Action $a -Principal $p -Force | Out-Null; \
         try {{ Start-ScheduledTask -TaskName $n -TaskPath $tp; $i=0; do {{ Start-Sleep -Milliseconds 400; $i++; $t=Get-ScheduledTask -TaskName $n -TaskPath $tp; $inf=Get-ScheduledTaskInfo -TaskName $n -TaskPath $tp }} while (($t.State -eq 'Running' -or $inf.LastTaskResult -eq 267011) -and $i -lt 75); \"$($inf.LastTaskResult)\" }} \
         finally {{ Unregister-ScheduledTask -TaskName $n -TaskPath $tp -Confirm:$false -ErrorAction SilentlyContinue }}",
        e = sys::ps_quote(exe),
        a = sys::ps_quote(args)
    );
    let (ok, out) = sys::ps(&script);
    (ok && out.trim().lines().last() == Some("0"), out)
}

pub(crate) fn task_state(path: &str, name: &str) -> String {
    let (_, out) = sys::ps(&format!("(Get-ScheduledTask -TaskPath {} -TaskName {} -ErrorAction SilentlyContinue).State", sys::ps_quote(path), sys::ps_quote(name)));
    out.trim().to_string()
}

// ---------------- scheduled tasks ----------------
fn list_tasks(folder: &str) -> Vec<(String, String, String)> {
    let (_, out) = sys::ps(&format!(
        "Get-ScheduledTask -TaskPath {} -ErrorAction SilentlyContinue | ForEach-Object {{ \"$($_.TaskPath)|$($_.TaskName)|$($_.State)\" }}",
        sys::ps_quote(folder)
    ));
    out.lines()
        .filter_map(|l| {
            let p: Vec<&str> = l.trim().splitn(3, '|').collect();
            (p.len() == 3).then(|| (p[0].to_string(), p[1].to_string(), p[2].to_string()))
        })
        .collect()
}

pub(crate) fn disable_task(log: &mut Log, path: &str, name: &str, state: &str, cat: Cat, force: bool) {
    let target = format!("Task {path}{name}");
    if state == "Disabled" {
        log.w(Lvl::Skip, format!("{target} already Disabled"));
        return;
    }
    let (ok, out) = sys::ps(&format!("Disable-ScheduledTask -TaskPath {} -TaskName {} | Out-Null", sys::ps_quote(path), sys::ps_quote(name)));
    if ok {
        record_once(&format!("TASK|{path}{name}"), obj(json!({"Category": cat.id(), "Kind": "Task", "TaskPath": path, "TaskName": name, "State": state, "Method": "Admin"})));
        log.w(Lvl::Set, format!("{target} : {state} -> Disabled"));
        return;
    }
    let why = out.lines().next().unwrap_or("").to_string();
    if !force {
        log.w(Lvl::Warn, format!("{target} : Windows refused (protected task: {why}). Left as-is."));
        return;
    }
    // Protected tasks: admins are denied, SYSTEM is not. Run schtasks once as SYSTEM via a throw-away task. No ACL/file changes.
    let (sok, sout) = run_as_system("schtasks.exe", &format!("/Change /TN \"{path}{name}\" /DISABLE"));
    let now = task_state(path, name);
    if now == "Disabled" {
        record_once(&format!("TASK|{path}{name}"), obj(json!({"Category": cat.id(), "Kind": "Task", "TaskPath": path, "TaskName": name, "State": state, "Method": "System"})));
        log.w_detail(Lvl::Set, format!("{target} : {state} -> Disabled (Windows protects this task, so the app used its built-in SYSTEM helper — this is normal)"), Some(format!("as SYSTEM; Disable-ScheduledTask was refused: {why}")));
    } else {
        log.w(Lvl::Warn, format!("{target} : refused even as SYSTEM (now {now}; {}). Harmless while the update services are Start=4.", if sok { "no change".to_string() } else { sout.lines().last().unwrap_or("").to_string() }));
    }
}

pub(crate) fn enable_task(log: &mut Log, path: &str, name: &str, to: &str) -> bool {
    let target = format!("Task {path}{name}");
    let (ok, out) = sys::ps(&format!("Enable-ScheduledTask -TaskPath {} -TaskName {} | Out-Null", sys::ps_quote(path), sys::ps_quote(name)));
    if ok {
        log.w(Lvl::Set, format!("{target} : Disabled -> {to}"));
        return true;
    }
    let _ = run_as_system("schtasks.exe", &format!("/Change /TN \"{path}{name}\" /ENABLE"));
    if task_state(path, name) != "Disabled" {
        log.w(Lvl::Set, format!("{target} : Disabled -> {to} (as SYSTEM)"));
        true
    } else {
        log.w(Lvl::Warn, format!("{target} : enable failed ({})", out.lines().next().unwrap_or("")));
        false
    }
}

// ---------------- firewall (outbound block per update service) ----------------
// Get-NetFirewallRule talks to the NetSecurity CIM provider and can return "Access is denied"
// even when elevated; that must never be treated as "rule missing". Inventory, Verify, the
// already-applied check, and Remove use INetFwPolicy2 (HNetCfg.FwPolicy2) first, then netsh.

enum FwQuery {
    Ok(String),
    /// The query itself failed (access denied, COM missing, netsh refused). Not the same as "no rules".
    Unavailable(String),
}

fn fw_inventory() -> FwQuery {
    match fw_inventory_com() {
        Ok(s) => FwQuery::Ok(s),
        Err(com_err) => match fw_inventory_netsh() {
            Ok(s) => FwQuery::Ok(s),
            Err(ns_err) => FwQuery::Unavailable(format!("COM: {com_err}; netsh: {ns_err}")),
        },
    }
}

fn fw_inventory_com() -> Result<String, String> {
    let names = FW_SERVICES.iter().map(|s| format!("{FW_PREFIX}{s}")).collect::<Vec<_>>().join("','");
    let (ok, out) = sys::ps(&format!(
        "$fw = New-Object -ComObject HNetCfg.FwPolicy2; \
         foreach($n in @('{names}')){{ try {{ $r = $fw.Rules.Item($n); if($null -eq $r){{ continue }}; $en = if($r.Enabled){{'True'}}else{{'False'}}; Write-Output (('{{0}}|{{1}}|{{2}}|{{3}}|{{4}}|COM') -f $r.Name,$r.DisplayName,$en,[int]$r.Direction,[int]$r.Action) }} catch {{}} }}; \
         Write-Output 'COM_OK'"
    ));
    if ok && out.lines().any(|l| l.trim() == "COM_OK") {
        Ok(out)
    } else {
        Err(if out.trim().is_empty() { "HNetCfg.FwPolicy2 failed".into() } else { out })
    }
}

fn parse_netsh_rule(out: &str, want: &str) -> Option<String> {
    let low = out.to_ascii_lowercase();
    if !low.contains(&want.to_ascii_lowercase()) {
        return None;
    }
    let mut enabled = "";
    let mut direction = "";
    let mut action = "";
    for line in out.lines() {
        let t = line.trim();
        let Some((k, v)) = t.split_once(':') else { continue };
        let k = k.trim().to_ascii_lowercase();
        let v = v.trim();
        if k == "enabled" { enabled = v; }
        else if k == "direction" { direction = v; }
        else if k == "action" { action = v; }
    }
    if enabled.is_empty() && direction.is_empty() && action.is_empty() {
        // Rule name is present but fields were not English; presence + success exit is enough to count it as in place.
        return Some(format!("{want}|{want}|Yes|Out|Block|netsh"));
    }
    Some(format!("{want}|{want}|{enabled}|{direction}|{action}|netsh"))
}

fn fw_inventory_netsh() -> Result<String, String> {
    let mut rows = Vec::new();
    let mut queried = false;
    let mut last_err = String::new();
    for s in FW_SERVICES {
        if svc_start(s).is_none() {
            continue;
        }
        let n = format!("{FW_PREFIX}{s}");
        let (ok, out) = sys::run("netsh", &["advfirewall", "firewall", "show", "rule", &format!("name={n}"), "verbose"]);
        let low = out.to_ascii_lowercase();
        if !ok && (low.contains("access is denied") || low.contains("access denied")) {
            last_err = out;
            continue;
        }
        queried = true;
        if let Some(row) = parse_netsh_rule(&out, &n) {
            rows.push(row);
        }
    }
    if !queried {
        return Err(if last_err.is_empty() { "netsh advfirewall failed".into() } else { last_err });
    }
    Ok(rows.join("\n"))
}

fn fw_rule_present(out: &str, want: &str) -> bool {
    out.lines().any(|l| firewall_rule_line_ok(l.trim(), want))
}

fn fw_com_remove(name: &str) -> Result<(), String> {
    let (ok, out) = sys::ps(&format!(
        "$fw=New-Object -ComObject HNetCfg.FwPolicy2; $fw.Rules.Remove({q}); 'removed'",
        q = sys::ps_quote(name)
    ));
    if ok && out.trim().ends_with("removed") { Ok(()) } else { Err(out) }
}

fn fw_netsh_remove(name: &str) -> Result<(), String> {
    let (ok, out) = sys::run("netsh", &["advfirewall", "firewall", "delete", "rule", &format!("name={name}")]);
    if ok { Ok(()) } else { Err(out) }
}

fn fw_com_add(name: &str, service: &str, desc: &str) -> Result<(), String> {
    let (ok, out) = sys::ps(&format!(
        "$fw=New-Object -ComObject HNetCfg.FwPolicy2; \
         $r=New-Object -ComObject HNetCfg.FwRule; \
         $r.Name={n}; $r.DisplayName={n}; $r.Description={d}; $r.Grouping='Win10Tweaks'; \
         $r.Direction=2; $r.Action=0; $r.Enabled=$true; $r.Profiles=2147483647; $r.ServiceName={s}; \
         $fw.Rules.Add($r); 'created'",
        n = sys::ps_quote(name),
        d = sys::ps_quote(desc),
        s = sys::ps_quote(service)
    ));
    if ok && out.trim().ends_with("created") { Ok(()) } else { Err(out) }
}

fn fw_netsh_add(name: &str, service: &str) -> Result<(), String> {
    let (ok, out) = sys::run(
        "netsh",
        &["advfirewall", "firewall", "add", "rule", &format!("name={name}"), "dir=out", "action=block", "profile=any", &format!("service={service}"), "enable=yes"],
    );
    if ok { Ok(()) } else { Err(out) }
}

/// Service-scoped firewall rules bind to the service SID. Type 0 (none) makes a service rule fail or not match.
/// Record the original and set Unrestricted (1) so the rule can be created. Revert puts the original back.
fn ensure_service_sid(log: &mut Log, name: &str) {
    match sys::reg_get(&svc_key(name), "ServiceSidType") {
        Cur::D(1) | Cur::D(3) => {}
        cur => {
            let old = match cur {
                Cur::D(v) => v,
                _ => 0,
            };
            record_once(
                &format!("SID|{name}"),
                obj(json!({"Category": "Updates", "Kind": "ServiceSidType", "Name": name, "Value": old})),
            );
            match sys::reg_set_dword(&svc_key(name), "ServiceSidType", 1) {
                Ok(()) => log.w(Lvl::Set, format!("Service {name} ServiceSidType : {old} -> 1 (needed for a service-scoped firewall rule)")),
                Err(e) => log.w(Lvl::Warn, format!("Service {name} ServiceSidType could not be set to 1 ({e}); the firewall rule may fail to create")),
            }
        }
    }
}

fn restore_service_sids(log: &mut Log) {
    let st = load_state();
    let ids: Vec<String> = st.keys().filter(|k| k.starts_with("SID|")).cloned().collect();
    for id in ids {
        let st = load_state();
        let Some(e) = st.get(&id).cloned() else { continue };
        let name = e["Name"].as_str().unwrap_or("").to_string();
        let val = num(&e["Value"]).unwrap_or(0);
        if name.is_empty() {
            forget(&id);
            continue;
        }
        let k = svc_key(&name);
        let cur = sys::reg_get(&k, "ServiceSidType");
        match sys::reg_set_dword(&k, "ServiceSidType", val) {
            Ok(()) => {
                log.w(Lvl::Set, format!("{k}\\ServiceSidType : {} -> {val} [original restored]", cur.show()));
                forget(&id);
            }
            Err(e) => log.error(Cat::Updates, &name, "couldn't restore ServiceSidType for", &e),
        }
    }
}

fn firewall_block(log: &mut Log) {
    let inv = fw_inventory();
    let mut inv_text = String::new();
    match &inv {
        FwQuery::Unavailable(e) if e.to_ascii_lowercase().contains("not available") || e.to_ascii_lowercase().contains("failed") && !e.to_ascii_lowercase().contains("access") => {
            // still try to create; verify afterwards
            log.w(Lvl::Info, format!("Firewall inventory could not be read yet ({}); will try to add rules and re-check.", e.lines().next().unwrap_or("")));
        }
        FwQuery::Ok(s) => inv_text = s.clone(),
        FwQuery::Unavailable(_) => {}
    }
    for s in FW_SERVICES {
        if svc_start(s).is_none() {
            log.w(Lvl::Skip, format!("Firewall {FW_PREFIX}{s}: service {s} not present"));
            continue;
        }
        let n = format!("{FW_PREFIX}{s}");
        if fw_rule_present(&inv_text, &n) {
            log.w(Lvl::Skip, format!("Firewall rule {n} already present (outbound block, service {s})"));
            continue;
        }
        ensure_service_sid(log, s);
        let desc = format!("Win10Tweaks: block outbound traffic of update service {s} (delete via Revert / Temporarily allow updates)");
        let mut err = String::new();
        let created = fw_com_add(&n, s, &desc)
            .or_else(|e| { err = format!("COM: {e}"); fw_netsh_add(&n, s) })
            .or_else(|e| {
                err = format!("{err}; netsh: {e}");
                let (ok, out) = sys::ps(&format!(
                    "New-NetFirewallRule -Name {nq} -DisplayName {nq} -Group 'Win10Tweaks' -Description {dq} -Direction Outbound -Action Block -Profile Any -Service {sq} -PolicyStore PersistentStore | Out-Null; 'created'",
                    nq = sys::ps_quote(&n),
                    dq = sys::ps_quote(&desc),
                    sq = sys::ps_quote(s)
                ));
                if ok { Ok(()) } else { Err(out) }
            });
        if let Err(e) = created {
            log.error(Cat::Updates, &n, "couldn't add firewall rule", format!("{err}; New-NetFirewallRule: {e}"));
            continue;
        }
        match fw_inventory() {
            FwQuery::Ok(text) => {
                inv_text = text;
                if fw_rule_present(&inv_text, &n) {
                    record_once(&format!("FW|{n}"), obj(json!({"Category": "Updates", "Kind": "Firewall", "Name": n})));
                    log.w(Lvl::Set, format!("Firewall rule {n} : <absent> -> Block outbound for service {s}"));
                } else {
                    log.error(Cat::Updates, &n, "couldn't add firewall rule", "the rule was added but could not be found by INetFwPolicy2 or netsh");
                }
            }
            FwQuery::Unavailable(e) => {
                // Create commands succeeded but we cannot re-read (should be rare if COM add worked). Don't call it missing.
                record_once(&format!("FW|{n}"), obj(json!({"Category": "Updates", "Kind": "Firewall", "Name": n})));
                log.w(Lvl::Set, format!("Firewall rule {n} : <absent> -> Block outbound for service {s} (could not re-query: {})", e.lines().next().unwrap_or("")));
            }
        }
    }
}

fn firewall_remove(log: &mut Log) {
    let mut names: Vec<String> = FW_SERVICES.iter().map(|s| format!("{FW_PREFIX}{s}")).collect();
    // If inventory works, also catch GUID-named rules whose DisplayName uses our prefix.
    if let FwQuery::Ok(text) = fw_inventory() {
        for line in text.lines() {
            let mut p = line.split('|');
            let name = p.next().unwrap_or("").trim();
            let display = p.next().unwrap_or("").trim();
            if name.starts_with(FW_PREFIX) || display.starts_with(FW_PREFIX) {
                if !name.is_empty() && !names.iter().any(|n| n.eq_ignore_ascii_case(name)) {
                    names.push(name.to_string());
                }
            }
        }
    }
    let mut any = false;
    for n in &names {
        if svc_start(n.strip_prefix(FW_PREFIX).unwrap_or("")).is_none() && n.starts_with(FW_PREFIX) {
            // still try to delete; the service may have been uninstalled
        }
        let r = fw_com_remove(n).or_else(|e| fw_netsh_remove(n).map_err(|e2| format!("COM: {e}; netsh: {e2}")));
        match r {
            Ok(()) => {
                any = true;
                log.w(Lvl::Set, format!("Firewall rule {n} : present -> deleted"));
            }
            Err(e) => {
                let low = e.to_ascii_lowercase();
                if low.contains("no rules") || low.contains("not found") || low.contains("cannot find") || low.contains("0x8000ffff") || low.is_empty() {
                    // nothing to delete
                } else if low.contains("access is denied") || low.contains("access denied") {
                    log.error(Cat::Updates, n, "couldn't remove firewall rules", &e);
                } else {
                    // COM Remove throws if the rule does not exist — ignore that.
                    if !low.contains("exception") && !low.contains("0x8000") {
                        log.w(Lvl::Info, format!("Firewall rule {n} : {e}"));
                    }
                }
            }
        }
    }
    if !any {
        log.w(Lvl::Skip, format!("No {FW_PREFIX}* firewall rules present"));
    }
    let st = load_state();
    for id in st.keys().filter(|k| k.starts_with("FW|")) {
        forget(id);
    }
}

// ---------------- Updates mode + temporary allow ----------------
fn set_mode(policy_only: bool) {
    let mut st = load_state();
    st.insert("MODE|Updates".into(), json!({"Category": "Updates", "Kind": "Mode", "PolicyOnly": policy_only, "RecordedAt": chrono::Local::now().format("%Y-%m-%dT%H:%M:%S").to_string()}));
    save_state(&st);
}

/// None = Updates never applied by this kit.
pub fn mode_policy_only() -> Option<bool> {
    load_state().get("MODE|Updates").map(|e| e["PolicyOnly"].as_bool().unwrap_or(false))
}

fn temp_path() -> PathBuf {
    root_dir().join("tempallow.json")
}

#[derive(Clone, Debug)]
pub struct TempAllow {
    pub since: String,
    /// None = until "Restore update kill" is clicked.
    pub expires: Option<chrono::NaiveDateTime>,
    pub task: bool,
}

const TS: &str = "%Y-%m-%d %H:%M:%S";

pub fn temp_allow_state() -> Option<TempAllow> {
    let raw = std::fs::read_to_string(temp_path()).ok()?;
    let v: Value = serde_json::from_str(raw.trim_start_matches('\u{feff}')).ok()?;
    if v["Active"].as_bool() != Some(true) {
        return None;
    }
    Some(TempAllow {
        since: v["Since"].as_str().unwrap_or("").to_string(),
        expires: v["Expires"].as_str().and_then(|s| chrono::NaiveDateTime::parse_from_str(s, TS).ok()),
        task: v["Task"].as_bool().unwrap_or(false),
    })
}

pub fn temp_expired(t: &TempAllow) -> bool {
    t.expires.is_some_and(|e| chrono::Local::now().naive_local() >= e)
}

fn norm_win_path(p: &Path) -> String {
    let s = p.to_string_lossy();
    let s = s.strip_prefix(r"\\?\").unwrap_or(&s);
    s.replace('/', "\\").to_ascii_lowercase()
}

fn paths_equal(a: &Path, b: &Path) -> bool {
    norm_win_path(a) == norm_win_path(b)
}

/// Installed copies the SYSTEM restore task may run directly (Program Files is admin-only write):
/// the InstallLocation recorded by the installer when it is under Program Files (an update is never moved,
/// so this covers current and pre-1.6.4 layouts),
/// the current default `C:\Program Files\Tweakinator 5000\`, the 1.5.3–1.6.3 default
/// `C:\Program Files\PrimeCrew Tweakinator 5000\`, and the 1.2.0–1.5.2 default
/// `C:\Program Files\PrimeCrew Software\PrimeCrew Tweakinator 5000\`.
fn installed_exe_candidates() -> Vec<PathBuf> {
    const EXES: &[&str] = &["Tweakinator5000.exe", "PrimeCrewTweakinator5000.exe"];
    const KEYS: &[&str] = &[
        r"HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\Tweakinator5000",
        r"HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\PrimeCrewTweakinator5000",
    ];
    let pf = PathBuf::from(std::env::var("ProgramFiles").unwrap_or_else(|_| r"C:\Program Files".into()));
    let mut v = vec![];
    let pf_key = format!("{}\\", norm_win_path(&pf));
    for key in KEYS {
        if let Some(loc) = sys::reg_get(key, "InstallLocation").as_text() {
            let loc = loc.trim().trim_matches('"').trim_end_matches('\\').to_string();
            // Only trust it under Program Files (admin-only write). A custom folder elsewhere may be
            // user-writable, so a SYSTEM task must not run it; that case uses the staging copy instead.
            if !loc.is_empty() && norm_win_path(Path::new(&loc)).starts_with(&pf_key) {
                for exe in EXES {
                    v.push(PathBuf::from(&loc).join(exe));
                }
            }
        }
    }
    for dir in [
        pf.join("Tweakinator 5000"),
        pf.join("PrimeCrew Tweakinator 5000"),
        pf.join("PrimeCrew Software").join("PrimeCrew Tweakinator 5000"),
    ] {
        for exe in EXES {
            v.push(dir.join(exe));
        }
    }
    v
}

/// Staging path used by earlier builds, and by a portable run of this build.
/// Keep this so a timer created by an older exe still fires.
fn legacy_restore_task_exe() -> PathBuf {
    PathBuf::from(std::env::var("ProgramFiles").unwrap_or_else(|_| r"C:\Program Files".into()))
        .join("Win10Tweaks")
        .join("win10_tweaks.exe")
}

/// The installed exe this process is running from, if any (either install layout).
fn running_installed_exe() -> Option<PathBuf> {
    let me = std::env::current_exe().ok()?;
    installed_exe_candidates().into_iter().find(|c| paths_equal(&me, c) && c.exists())
}

/// Exe the SYSTEM restore task should run.
/// Installed copy: point at the installed exe (Program Files is admin-only write), whichever layout it is in.
/// Portable / other: copy to the legacy staging path so older timers and this flow stay compatible.
fn restore_task_exe() -> PathBuf {
    running_installed_exe().unwrap_or_else(legacy_restore_task_exe)
}

/// One-shot SYSTEM task that runs the restore exe with --restore-wu-kill at `at`.
/// When not already running from the installed (or staging) path, the exe is copied to the
/// legacy Program Files staging folder (admin-only write) so a SYSTEM task never runs a user-writable file.
fn schedule_restore(log: &mut Log, at: chrono::NaiveDateTime) -> bool {
    let dst = restore_task_exe();
    let me = std::env::current_exe().ok();
    let already_there = me.as_deref().is_some_and(|p| paths_equal(p, &dst));
    if !already_there {
        let _ = std::fs::create_dir_all(dst.parent().unwrap());
        if let Some(src) = &me {
            if let Err(e) = std::fs::copy(src, &dst) {
                if !dst.exists() {
                    log.w(Lvl::Warn, format!("Timed restore task not created: copy to {} failed ({e}). Keep this app open or reopen it after the time is up.", dst.display()));
                    return false;
                }
            }
        }
    }
    let (ok, out) = sys::ps(&format!(
        "$a=New-ScheduledTaskAction -Execute {exe} -Argument '{RESTORE_FLAG}'; \
         $t=New-ScheduledTaskTrigger -Once -At ([datetime]::ParseExact('{when}','yyyy-MM-dd HH:mm:ss',[Globalization.CultureInfo]::InvariantCulture)); \
         $p=New-ScheduledTaskPrincipal -UserId 'NT AUTHORITY\\SYSTEM' -LogonType ServiceAccount -RunLevel Highest; \
         $s=New-ScheduledTaskSettingsSet -StartWhenAvailable -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries -ExecutionTimeLimit (New-TimeSpan -Minutes 30); \
         Register-ScheduledTask -TaskName '{RESTORE_TASK_NAME}' -TaskPath '{RESTORE_TASK_PATH}' -Action $a -Trigger $t -Principal $p -Settings $s -Description 'Win10Tweaks: re-apply the Windows Update kill after a temporary allow (one-shot, deletes itself)' -Force | Out-Null",
        exe = sys::ps_quote(&dst.display().to_string()),
        when = at.format(TS)
    ));
    if ok {
        log.w(Lvl::Set, format!("Task {RESTORE_TASK_PATH}{RESTORE_TASK_NAME} : <absent> -> runs once at {} as SYSTEM ({} {RESTORE_FLAG})", at.format(TS), dst.display()));
        true
    } else {
        log.w(Lvl::Warn, format!("Timed restore task not created ({}). Keep this app open or reopen it after the time is up.", out.lines().next().unwrap_or("")));
        false
    }
}

fn delete_restore_task(log: &mut Log) {
    let (_, out) = sys::ps(&format!(
        "$t=Get-ScheduledTask -TaskPath '{RESTORE_TASK_PATH}' -TaskName '{RESTORE_TASK_NAME}' -ErrorAction SilentlyContinue; if($t){{ Unregister-ScheduledTask -TaskPath '{RESTORE_TASK_PATH}' -TaskName '{RESTORE_TASK_NAME}' -Confirm:$false; 'removed' }}"
    ));
    if out.trim().ends_with("removed") {
        log.w(Lvl::Set, format!("Task {RESTORE_TASK_PATH}{RESTORE_TASK_NAME} : registered -> removed"));
    }
    // Never delete the installed app. Only remove the legacy staging copy used when a
    // portable (or older) build scheduled the timer. A running exe can't delete itself.
    let staged = legacy_restore_task_exe();
    let running_staged = std::env::current_exe().ok().is_some_and(|p| paths_equal(&p, &staged));
    if staged.exists() && !running_staged && std::fs::remove_file(&staged).is_ok() {
        log.w(Lvl::Set, format!("{} : present -> deleted", staged.display()));
        let _ = std::fs::remove_dir(staged.parent().unwrap());
    }
}

fn clear_temp_allow(log: &mut Log) {
    if temp_path().exists() {
        let _ = std::fs::remove_file(temp_path());
        log.w(Lvl::Set, "Temporary update allow : active -> ended (kill state is authoritative again)");
    }
    delete_restore_task(log);
}

/// Lifts ONLY what Store / WinGet need: no-connect + dead-WSUS policies, the NoWU firewall rules, and wuauserv + UsoSvc
/// (back to their recorded originals). NoAutoUpdate/AUOptions/NoAutoReboot/SetDisableUXWUAccess, WaaSMedicSvc (key stays locked),
/// uhssvc, the disabled tasks and DO mode are untouched, so Windows does not auto-install OS updates in the window.
pub fn temp_allow(log: &mut Log, minutes: Option<u32>) {
    log.w(Lvl::Info, format!("Temporarily allowing Windows Update ({}).", minutes.map(|m| format!("{m} minutes")).unwrap_or("until you click Restore update kill".into())));
    for it in REG.iter().filter(|i| i.cat == Cat::Updates && TEMP_LIFT_REG.contains(&i.name)) {
        revert_reg_item(log, it);
    }
    firewall_remove(log);
    for (s, def, ddef) in SERVICES.iter().filter(|(s, _, _)| TEMP_LIFT_SERVICES.contains(s)) {
        revert_service(log, s, *def, *ddef);
        if svc_start(s) == Some(4) {
            // Nothing recorded (kill applied by another tool?): use Manual for the window; Restore sets 4 again.
            set_service(log, s, 3, None, false, false);
        }
    }
    for s in TEMP_LIFT_SERVICES {
        let (ok, out) = sys::ps(&format!("$s=Get-Service -Name {n}; if($s.Status -ne 'Running'){{ Start-Service -Name {n}; 'started' }}", n = sys::ps_quote(s)));
        if ok && out.trim() == "started" {
            log.w(Lvl::Set, format!("Service {s} : Stopped -> Running"));
        } else if !ok {
            log.w(Lvl::Warn, format!("Service {s} : could not start ({})", out.lines().next().unwrap_or("")));
        }
    }
    let now = chrono::Local::now().naive_local();
    let exp = minutes.map(|m| now + chrono::Duration::minutes(m as i64));
    let task = exp.is_some_and(|e| schedule_restore(log, e));
    let _ = std::fs::create_dir_all(root_dir());
    let _ = std::fs::write(
        temp_path(),
        serde_json::to_string_pretty(&json!({"Active": true, "Since": now.format(TS).to_string(), "Expires": exp.map(|e| e.format(TS).to_string()), "Task": task})).unwrap_or_default(),
    );
    log.w(Lvl::Set, format!("Temporary update allow : off -> ON{}", exp.map(|e| format!(" until {}", e.format(TS))).unwrap_or_default()));
    log.w(Lvl::Warn, "UPDATES TEMPORARILY ALLOWED: Windows Update can reach the internet. Update your Store / WinGet apps, then click Restore update kill.");
    log.w(Lvl::Info, "Still in force: NoAutoUpdate=1 / AUOptions=1 (no automatic OS installs), WaaSMedicSvc disabled + key locked, update tasks disabled.");
    log.done("Updates temporarily allowed");
}

/// Re-applies the Updates category exactly like Apply (same mode as last Apply; default = full kill). No restore point.
pub fn restore_kill(log: &mut Log) {
    log.w(Lvl::Info, "Restoring the Windows Update kill (same as Apply > Updates).");
    log.w(Lvl::Info, LOG_LEGEND);
    log.w(Lvl::Warn, SECURITY_NOTE);
    apply_updates(log, mode_policy_only().unwrap_or(false));
    let e = log.errors;
    if e == 0 {
        log.w(Lvl::Info, "Restore update kill finished. Everything worked. Reboot, then Verify.");
    } else {
        log.w(Lvl::Warn, format!("Restore update kill finished with {}. Reboot, then Verify.", problem::problems_phrase(e)));
    }
    log.emit_summary("Restore update kill finished");
    log.done("Update kill restored");
}

/// Headless entry for the one-shot SYSTEM task (no window).
pub fn headless_restore() {
    let (tx, _rx) = std::sync::mpsc::channel();
    let mut log = Log::new(tx, "RestoreWUKill");
    if temp_allow_state().is_none() {
        log.w(Lvl::Info, "No temporary allow active; nothing to restore.");
        clear_temp_allow(&mut log);
        return;
    }
    restore_kill(&mut log);
}

fn apply_updates(log: &mut Log, policy_only: bool) {
    set_mode(policy_only);
    apply_reg_mode(log, Cat::Updates, policy_only);
    if policy_only {
        log.w(Lvl::Info, "Policy only: services, tasks, service-key ACLs and firewall untouched.");
    } else {
        // Tasks first, so Medic/Orchestrator cannot immediately re-enable the services disabled next.
        for f in UPDATE_TASK_FOLDERS {
            let tasks = list_tasks(f);
            if tasks.is_empty() {
                log.w(Lvl::Skip, format!("Task folder {f} empty / not present"));
            }
            for (p, n, s) in tasks {
                disable_task(log, &p, &n, &s, Cat::Updates, true);
            }
        }
        for (s, _, _) in SERVICES {
            set_service(log, s, 4, None, true, true);
        }
        firewall_block(log);
        log.w(Lvl::Info, "Settings > Windows Update will error/be blank while UsoSvc + wuauserv are disabled (expected). Reboot to finish.");
    }
    clear_temp_allow(log);
}

// ---------------- apply ----------------
pub fn restore_point(log: &mut Log) -> bool {
    log.w(Lvl::Info, "Creating System Restore point...");
    let (ok, out) = sys::ps(
        "Checkpoint-Computer -Description 'Win10Tweaks - before Apply (GUI)' -RestorePointType MODIFY_SETTINGS -WarningVariable w -WarningAction SilentlyContinue; if($w){ 'WARN: ' + ($w -join ' ') } else { 'OK' }",
    );
    if ok && out.trim_end().ends_with("OK") {
        log.w(Lvl::Set, "System Restore point : <none> -> created");
        true
    } else if ok {
        log.w(Lvl::Warn, format!("Restore point not created: {out} (Windows allows one per 24h by default)"));
        true
    } else {
        log.error_opt(None, "a System Restore point", "couldn't create", &format!("{} (System Protection off for C:? Enable it in SystemPropertiesProtection.exe)", out.lines().next().unwrap_or("")));
        false
    }
}

const WU_POL: &str = r"HKLM:\SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate";
const PIN_INFO: &str = "TargetReleaseVersionInfo";
const PIN_STATE: &str = "PIN|Win11";

fn apply_pin_version(log: &mut Log) {
    apply_reg(log, Cat::PinWin11);
    let dv = sys::display_version();
    if dv.trim().is_empty() {
        log.error(Cat::PinWin11, "DisplayVersion", "couldn't read", "the Windows DisplayVersion (for example 25H2) is missing, so the pin was not written");
        return;
    }
    if dv.eq_ignore_ascii_case("24H2") {
        log.w(Lvl::Warn, "Windows 11 24H2 Home and Pro reached end of updates on 13 October 2026. Pinning 24H2 does not invent security updates.");
    }
    if sys::is_home_edition() {
        log.w(Lvl::Warn, "This PC is Windows 11 Home. The official version pin may be ignored. The Pause updates slider, or (in Expert mode) the hard update kill, are fallbacks.");
    }
    let target = format!("{WU_POL}\\{PIN_INFO}");
    let cur = sys::reg_get(WU_POL, PIN_INFO);
    if matches!(&cur, Cur::S(s) if s == &dv) {
        record_once(PIN_STATE, obj(json!({"Category": "PinWin11", "Kind": "Pin", "PinnedVersion": dv})));
        log.w(Lvl::Skip, format!("{target} already = {dv}"));
        return;
    }
    let (existed, kind, value) = match &cur {
        Cur::Absent => (false, Value::Null, Value::Null),
        Cur::D(v) => (true, json!("DWord"), json!(v)),
        Cur::S(s) => (true, json!("String"), json!(s)),
        Cur::Other(k) => (true, json!(k), Value::Null),
    };
    record_once(
        &format!("REG|{WU_POL}|{PIN_INFO}"),
        obj(json!({"Category": "PinWin11", "Kind": "Registry", "Path": WU_POL, "Name": PIN_INFO, "Existed": existed, "ValueKind": kind, "Value": value})),
    );
    record_once(PIN_STATE, obj(json!({"Category": "PinWin11", "Kind": "Pin", "PinnedVersion": dv})));
    match sys::reg_set_string(WU_POL, PIN_INFO, &dv) {
        Ok(()) => log.w(Lvl::Set, format!("{target} : {} -> {dv} (String)", cur.show())),
        Err(e) => log.error(Cat::PinWin11, &target, "couldn't write", &e),
    }
}

fn pinned_version() -> Option<String> {
    load_state().get(PIN_STATE).and_then(|e| e["PinnedVersion"].as_str().map(|s| s.to_string()))
}

fn pin_info_matches() -> bool {
    match sys::reg_get(WU_POL, PIN_INFO) {
        Cur::S(s) if !s.is_empty() => {
            if let Some(p) = pinned_version() {
                s == p
            } else {
                s == sys::display_version()
            }
        }
        _ => false,
    }
}

fn apply_classic_menu(log: &mut Log) {
    for key in CLASSIC_MENU_KEYS {
        let existed = sys::key_exists(key);
        let cur = sys::reg_get(key, "");
        if existed && matches!(cur, Cur::S(ref s) if s.is_empty()) {
            log.w(Lvl::Skip, format!("{key}\\(default) already empty"));
            continue;
        }
        let prev = match &cur {
            Cur::S(s) => json!(s),
            _ => Value::Null,
        };
        record_once(
            &format!("KEY|{key}"),
            obj(json!({"Category": "ClassicMenu", "Kind": "ClassicMenuKey", "Path": key, "Existed": existed, "Default": prev})),
        );
        if let Err(e) = sys::reg_create_key(key) {
            log.error(Cat::ClassicMenu, key, "couldn't create", &e);
            continue;
        }
        match sys::reg_set_string(key, "", "") {
            Ok(()) => log.w(Lvl::Set, format!("{key}\\(default) : {} -> \"\" (empty)", cur.show())),
            Err(e) => log.error(Cat::ClassicMenu, key, "couldn't write", &e),
        }
    }
    log.w(Lvl::Info, "Restart Explorer to see the classic right-click menu. This workaround may break after a Windows update.");
}

fn classic_menu_ok() -> bool {
    CLASSIC_MENU_KEYS.iter().all(|key| sys::key_exists(key) && matches!(sys::reg_get(key, ""), Cur::S(ref s) if s.is_empty()))
}

fn revert_classic_menu(log: &mut Log) {
    let st = load_state();
    for key in CLASSIC_MENU_KEYS {
        let id = format!("KEY|{key}");
        match st.get(&id) {
            Some(e) if e["Existed"].as_bool() == Some(true) => {
                if let Some(prev) = e["Default"].as_str() {
                    match sys::reg_set_string(key, "", prev) {
                        Ok(()) => log.w(Lvl::Set, format!("{key}\\(default) : restored original")),
                        Err(e) => log.error(Cat::ClassicMenu, key, "couldn't restore", &e),
                    }
                }
                forget(&id);
            }
            Some(_) => {
                match sys::reg_delete_key(key) {
                    Ok(()) => log.w(Lvl::Set, format!("{key} : present -> deleted (created by this app)")),
                    Err(e) => log.error(Cat::ClassicMenu, key, "couldn't remove", &e),
                }
                // If the parent CLSID key is now empty, leave it; delete_subkey_all on InprocServer32 is enough.
                forget(&id);
            }
            None => {
                if classic_key_is_ours(key) {
                    match sys::reg_delete_key(key) {
                        Ok(()) => log.w(Lvl::Set, format!("{key} : present -> deleted [no recorded original; empty key removed]")),
                        Err(e) => log.error(Cat::ClassicMenu, key, "couldn't remove", &e),
                    }
                } else {
                    log.w(Lvl::Skip, format!("{key} not created by this kit; left alone"));
                }
            }
        }
    }
}

fn classic_key_is_ours(key: &str) -> bool {
    sys::key_exists(key) && matches!(sys::reg_get(key, ""), Cur::S(ref s) if s.is_empty())
}

fn apply_zip_folders(log: &mut Log) {
    match sys::archive_app_registered() {
        Some(app) => log.w(Lvl::Info, format!("Another archive app is registered ({app}), so .zip files can still be opened.")),
        None => log.w(Lvl::Warn, "No other archive app (for example 7-Zip, NanaZip, PeaZip, WinRAR, or Bandizip) is registered. After this tweak, this account may have no way to open .zip files until you install one. The system Compressed Folder component is not deleted."),
    }
    let key = ZIP_CLSID_KEY;
    let existed = sys::key_exists(key);
    let cur = sys::reg_get(key, "");
    if existed && matches!(cur, Cur::S(ref s) if s.is_empty()) {
        log.w(Lvl::Skip, format!("{key}\\(default) already empty"));
        return;
    }
    let prev = match &cur {
        Cur::S(s) => json!(s),
        _ => Value::Null,
    };
    record_once(
        &format!("KEY|{key}"),
        obj(json!({"Category": "ZipFolders", "Kind": "ZipOverride", "Path": key, "Existed": existed, "Default": prev})),
    );
    if let Err(e) = sys::reg_create_key(key) {
        log.error(Cat::ZipFolders, key, "couldn't create", &e);
        return;
    }
    match sys::reg_set_string(key, "", "") {
        Ok(()) => log.w(Lvl::Set, format!("{key}\\(default) : {} -> \"\" (per-user override; HKLM CompressedFolder CLSID not changed)", cur.show())),
        Err(e) => log.error(Cat::ZipFolders, key, "couldn't write", &e),
    }
}

fn zip_folders_ok() -> bool {
    sys::key_exists(ZIP_CLSID_KEY) && matches!(sys::reg_get(ZIP_CLSID_KEY, ""), Cur::S(ref s) if s.is_empty())
}

fn revert_zip_folders(log: &mut Log) {
    let key = ZIP_CLSID_KEY;
    let id = format!("KEY|{key}");
    let st = load_state();
    match st.get(&id) {
        Some(e) if e["Existed"].as_bool() == Some(true) => {
            if let Some(prev) = e["Default"].as_str() {
                match sys::reg_set_string(key, "", prev) {
                    Ok(()) => log.w(Lvl::Set, format!("{key}\\(default) : restored original")),
                    Err(e) => log.error(Cat::ZipFolders, key, "couldn't restore", &e),
                }
            }
            forget(&id);
        }
        Some(_) | None => {
            if sys::key_exists(key) {
                match sys::reg_delete_key(key) {
                    Ok(()) => log.w(Lvl::Set, format!("{key} : present -> deleted (per-user override removed; system zip support is unchanged)")),
                    Err(e) => log.error(Cat::ZipFolders, key, "couldn't remove", &e),
                }
            }
            forget(&id);
        }
    }
}

// ---------------- solid black taskbar (AccentPalette) ----------------
fn hex_encode(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn hex_decode(s: &str) -> Option<Vec<u8>> {
    if s.len() % 2 != 0 {
        return None;
    }
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(s.get(i..i + 2)?, 16).ok()).collect()
}

fn palette_id() -> String {
    format!("BIN|{ACCENT_KEY}|{ACCENT_PALETTE}")
}

/// Registry values (dark mode, accent on taskbar, no transparency, black accent) plus the three taskbar/Start
/// entries of AccentPalette. Everything else in the palette stays as it was, and the original bytes are saved.
fn apply_black_taskbar(log: &mut Log) {
    apply_reg(log, Cat::BlackTaskbar);
    let target = format!("{ACCENT_KEY}\\{ACCENT_PALETTE}");
    let cur = sys::reg_get(ACCENT_KEY, ACCENT_PALETTE);
    let orig = sys::reg_get_binary(ACCENT_KEY, ACCENT_PALETTE);
    if matches!(cur, Cur::Other(_)) && orig.is_none() {
        log.w(Lvl::Warn, format!("{target} is not a binary value; left alone"));
        return;
    }
    if orig.as_deref().is_some_and(palette_is_black) {
        log.w(Lvl::Skip, format!("{target} already black for the taskbar and Start"));
        return;
    }
    let existed = orig.is_some();
    record_once(
        &palette_id(),
        obj(json!({"Category": "BlackTaskbar", "Kind": "RegistryBinary", "Path": ACCENT_KEY, "Name": ACCENT_PALETTE,
                   "Existed": existed, "Hex": orig.as_deref().map(hex_encode)})),
    );
    let new = black_palette(orig.as_deref());
    match sys::reg_set_raw(ACCENT_KEY, ACCENT_PALETTE, "Binary", &new) {
        Ok(()) => log.w(Lvl::Set, format!("{target} : {} -> taskbar and Start shades black (entries 4-6; other colors kept)", if existed { "32 bytes" } else { "<absent>" })),
        Err(e) => log.error(Cat::BlackTaskbar, &target, "couldn't write", &e),
    }
    log.w(Lvl::Info, "The taskbar usually turns black right away. If it does not, restart Explorer or sign out and back in. Windows 11 may keep some taskbar shades until the next sign-in.");
}

fn black_taskbar_palette_ok() -> bool {
    sys::reg_get_binary(ACCENT_KEY, ACCENT_PALETTE).as_deref().is_some_and(palette_is_black)
}

fn revert_black_taskbar(log: &mut Log) {
    let id = palette_id();
    let target = format!("{ACCENT_KEY}\\{ACCENT_PALETTE}");
    let st = load_state();
    match st.get(&id) {
        Some(e) if e["Existed"].as_bool() == Some(true) => {
            match e["Hex"].as_str().and_then(hex_decode) {
                Some(bytes) => match sys::reg_set_raw(ACCENT_KEY, ACCENT_PALETTE, "Binary", &bytes) {
                    Ok(()) => {
                        log.w(Lvl::Set, format!("{target} : restored original {} bytes", bytes.len()));
                        forget(&id);
                    }
                    Err(x) => log.error(Cat::BlackTaskbar, &target, "couldn't restore", &x),
                },
                None => log.w(Lvl::Warn, format!("{target} : saved original is unreadable; left alone")),
            }
        }
        Some(_) => {
            if sys::reg_get(ACCENT_KEY, ACCENT_PALETTE) != Cur::Absent {
                match sys::reg_delete_value(ACCENT_KEY, ACCENT_PALETTE) {
                    Ok(()) => log.w(Lvl::Set, format!("{target} : present -> <absent> [was not set before]")),
                    Err(x) => log.error(Cat::BlackTaskbar, &target, "couldn't restore", &x),
                }
            }
            forget(&id);
        }
        None => log.w(Lvl::Skip, format!("{target} not changed by this kit (no recorded original); left alone. Pick an accent color in Settings > Personalization > Colors.")),
    }
}


// ---------------- Windows AI Components Host (WSAIFabricSvc) ----------------
// Stops the service and sets it to Manual (never Disabled). Original start type, including
// delayed auto-start, is saved as SVC|WSAIFabricSvc (same format as the update-service entries).

const AI_SVC: &str = sys::AI_HOST_SERVICE;

fn ai_state_id() -> String {
    format!("SVC|{AI_SVC}")
}

fn start_name(start: u32, delayed: bool) -> String {
    match (start, delayed) {
        (2, true) => "Automatic (Delayed Start)".into(),
        (2, false) => "Automatic".into(),
        (3, _) => "Manual".into(),
        (4, _) => "Disabled".into(),
        (v, _) => format!("Start={v}"),
    }
}

fn ai_process_line() -> String {
    let (n, bytes, unread) = sys::process_stats(sys::AI_HOST_PROCESS);
    let mem = if unread > 0 && unread == n {
        "memory not readable".to_string()
    } else if unread > 0 {
        format!("{:.0} MB working set ({} not readable)", bytes as f64 / 1048576.0, unread)
    } else {
        format!("{:.0} MB working set", bytes as f64 / 1048576.0)
    };
    format!("{} {} process(es), {mem}", n, sys::AI_HOST_PROCESS)
}

fn apply_ai_host(log: &mut Log) {
    let target = format!("Service {AI_SVC}");
    if !sys::is_windows_11() || !sys::svc_exists(AI_SVC) {
        log.w(Lvl::Skip, format!("{target} is not present on this PC (Windows 11 24H2 or later only); nothing changed"));
        return;
    }
    let cfg = match sys::svc_config(AI_SVC) {
        Ok(c) => c,
        Err(e) => {
            log.error(Cat::AiHost, &target, "couldn't read the configuration of", &e);
            return;
        }
    };
    let before = start_name(cfg.start, cfg.delayed);
    if cfg.start == 4 {
        log.w(Lvl::Skip, format!("{target} is Disabled already; left alone (this tweak never sets Disabled)"));
    } else if cfg.start == 3 {
        log.w(Lvl::Skip, format!("{target} start type already = Manual"));
    } else {
        let d = match sys::reg_get(&svc_key(AI_SVC), "DelayedAutostart") {
            Cur::D(v) => json!(v),
            _ if cfg.delayed => json!(1),
            _ => Value::Null,
        };
        record_once(&ai_state_id(), obj(json!({"Category": "AiHost", "Kind": "Service", "Name": AI_SVC, "Start": cfg.start, "DelayedAutostart": d})));
        match sys::svc_set_start(AI_SVC, 3, false) {
            Ok(()) => {
                let now = sys::svc_config(AI_SVC).map(|c| c.start).unwrap_or(0);
                if now == 3 {
                    log.w(Lvl::Set, format!("{target} start type : {before} -> Manual (via the Service Control Manager)"));
                } else {
                    log.error(Cat::AiHost, &target, "couldn't change the start type of", &format!("still Start={now}"));
                }
            }
            Err(e) => log.error(Cat::AiHost, &target, "couldn't change the start type of", &e),
        }
    }
    match sys::svc_stop(AI_SVC) {
        Ok(true) => log.w(Lvl::Set, format!("{target} : Running -> Stopped")),
        Ok(false) => log.w(Lvl::Skip, format!("{target} was not running")),
        Err(e) => log.w(Lvl::Warn, format!("{target} : could not stop it now ({e}). With start type Manual it will not start by itself after the next restart.")),
    }
    log.w(Lvl::Info, format!("Now: {}", ai_process_line()));
    log.w(Lvl::Warn, "Recall, Click to Do, semantic search and similar AI features may stop working while this service is stopped. Windows may start the service again, and an update may reset its start type; Apply this card again if that happens.");
}

fn revert_ai_host(log: &mut Log) {
    let target = format!("Service {AI_SVC}");
    if !sys::svc_exists(AI_SVC) {
        log.w(Lvl::Skip, format!("{target} is not present on this PC; nothing to revert"));
        return;
    }
    let id = ai_state_id();
    let st = load_state();
    let Some(e) = st.get(&id) else {
        log.w(Lvl::Skip, format!("{target} was not changed by this app (no recorded original); left alone"));
        return;
    };
    let start = num(&e["Start"]).unwrap_or(3);
    let delayed = num(&e["DelayedAutostart"]) == Some(1);
    let cur = sys::svc_config(AI_SVC).ok();
    if cur.map(|c| (c.start, c.start == 2 && c.delayed)) == Some((start, start == 2 && delayed)) {
        log.w(Lvl::Skip, format!("{target} start type already = {}", start_name(start, delayed)));
    } else {
        match sys::svc_set_start(AI_SVC, start, delayed) {
            Ok(()) => log.w(Lvl::Set, format!("{target} start type : {} -> {} [original restored]", cur.map(|c| start_name(c.start, c.delayed)).unwrap_or_default(), start_name(start, delayed))),
            Err(x) => {
                log.error(Cat::AiHost, &target, "couldn't restore the start type of", &x);
                return;
            }
        }
    }
    if start == 2 {
        match sys::svc_start_now(AI_SVC) {
            Ok(()) => log.w(Lvl::Set, format!("{target} : started again (it was Automatic before)")),
            Err(x) => log.w(Lvl::Warn, format!("{target} : could not start it now ({x}); it starts at the next boot")),
        }
    } else {
        log.w(Lvl::Info, format!("{target} : original start type was not Automatic, so it is not started now"));
    }
    forget(&id);
}

fn verify_ai_host(log: &mut Log, ctx: ViewCtx) {
    if !Cat::AiHost.is_visible(ctx) {
        return;
    }
    let target = format!("[AiHost] Service {AI_SVC}");
    match sys::svc_config(AI_SVC) {
        Ok(c) if c.start == 3 => log.w(Lvl::Pass, format!("{target} start type = Manual")),
        Ok(c) if c.start == 4 => log.w(Lvl::Pass, format!("{target} start type = Disabled (set outside this app)")),
        Ok(c) => log.w(Lvl::Fail, format!("{target} start type = {} (not Manual)", start_name(c.start, c.delayed))),
        Err(e) => log.w(Lvl::Warn, format!("{target} : could not read the configuration ({e})")),
    }
    if let Ok(s) = sys::svc_state(AI_SVC) {
        if s == "Running" {
            log.w(Lvl::Warn, format!("{target} is running again (Windows may restart it; Apply this card again to stop it)"));
        } else {
            log.w(Lvl::Info, format!("{target} status: {s}"));
        }
    }
    let (n, _, _) = sys::process_stats(sys::AI_HOST_PROCESS);
    let line = ai_process_line();
    if n == 0 {
        log.w(Lvl::Pass, format!("[AiHost] {line}"));
    } else {
        log.w(Lvl::Warn, format!("[AiHost] {line} (still running or started again)"));
    }
}

// ---------------- Memory for graphics and AI acceleration (IntelligentCarveout): detection only ----------------

fn unified_memory_report(log: &mut Log, ctx: ViewCtx) {
    if !Cat::UnifiedMemory.is_visible(ctx) {
        return;
    }
    match sys::unified_memory_dll() {
        Some(p) => log.w(Lvl::Info, format!("[UnifiedMemory] {p} is present: this Windows build ships the unified-memory Settings handler.")),
        None => log.w(Lvl::Info, "[UnifiedMemory] SettingsHandlers_UnifiedMemory.dll is not present."),
    }
    log.w(Lvl::Info, "[UnifiedMemory] Microsoft has not documented where the \"Memory for graphics and AI acceleration\" setting is stored, so its current value is not read and nothing is changed. Detection only.");
}

// ---------------- Turn off AI in Google Chrome ----------------
// 18 Chrome policies under HKLM\SOFTWARE\Policies\Google\Chrome (catalog REG, Cat::ChromeAI). Originals are saved
// by set_reg like every registry tweak. Revert restores them and removes the Chrome policy key (and Policies\Google)
// only when it ends up empty.

const CHROME_POL_KEY: &str = crate::catalog::CHROME_POL;
const GOOGLE_POL_KEY: &str = r"HKLM:\SOFTWARE\Policies\Google";

fn key_is_empty(key: &str) -> bool {
    sys::key_exists(key) && sys::reg_enum_raw(key).is_empty() && sys::reg_subkeys(key).is_empty()
}

fn apply_chrome_ai(log: &mut Log) {
    if !sys::chrome_installed() && !load_state().keys().any(|k| k.starts_with(&format!("REG|{CHROME_POL_KEY}|"))) {
        log.w(Lvl::Skip, "Google Chrome is not installed on this PC; nothing changed");
        return;
    }
    apply_reg(log, Cat::ChromeAI);
    log.w(Lvl::Info, "Chrome shows \"Managed by your organization\" in its menu while these policies are set; Revert removes that. Restart Chrome if it is open.");
    log.w(Lvl::Info, "Check the result in Chrome at chrome://policy.");
}

fn revert_chrome_ai(log: &mut Log) {
    for it in REG.iter().filter(|i| i.cat == Cat::ChromeAI) {
        revert_reg_item(log, it);
    }
    for key in [CHROME_POL_KEY, GOOGLE_POL_KEY] {
        if key_is_empty(key) {
            match sys::reg_delete_key(key) {
                Ok(()) => log.w(Lvl::Set, format!("{key} : empty -> deleted")),
                Err(e) => log.w(Lvl::Warn, format!("{key} : empty, but could not be removed ({e})")),
            }
        }
    }
}

fn verify_chrome_ai(log: &mut Log, ctx: ViewCtx) {
    if !Cat::ChromeAI.is_visible(ctx) {
        return;
    }
    log.w(Lvl::Info, "[ChromeAI] Chrome lists these policies at chrome://policy (reload policies there, or restart Chrome).");
}

// ---------------- Stop Edge's default PDF viewer recommendation ----------------
// ShowPDFDefaultRecommendationsEnabled=0 (REG_DWORD) under HKLM\SOFTWARE\Policies\Microsoft\Edge (catalog REG, Cat::EdgePdf).
// The original value is saved by set_reg. Whether the Edge policy key existed before is saved too, so Revert removes
// the key only if this card created it and it is empty afterwards. A per-user HKCU value of 1 is reported by Verify.

const EDGE_POL_KEY: &str = crate::catalog::EDGE_POL;
const EDGE_POL_CU_KEY: &str = r"HKCU:\Software\Policies\Microsoft\Edge";
const EDGE_PDF_NAME: &str = "ShowPDFDefaultRecommendationsEnabled";
const EDGE_KEY_STATE: &str = "KEY|EdgePdf|HKLM";

fn apply_edge_pdf(log: &mut Log) {
    let existed = sys::key_exists(EDGE_POL_KEY);
    record_once(EDGE_KEY_STATE, obj(json!({"Category": "EdgePdf", "Kind": "KeyExisted", "Path": EDGE_POL_KEY, "KeyExisted": existed})));
    apply_reg(log, Cat::EdgePdf);
    if sys::reg_get(EDGE_POL_CU_KEY, EDGE_PDF_NAME) == Cur::D(1) {
        log.w(Lvl::Warn, format!("{EDGE_POL_CU_KEY}\\{EDGE_PDF_NAME} = 1 (per-user policy turns the recommendations on). The machine policy normally wins, but check edge://policy after restarting Edge."));
    }
    log.w(Lvl::Info, "Restart Microsoft Edge to see the change (edge://policy lists the policy).");
}

fn revert_edge_pdf(log: &mut Log) {
    for it in REG.iter().filter(|i| i.cat == Cat::EdgePdf) {
        revert_reg_item(log, it);
    }
    let st = load_state();
    let created = st.get(EDGE_KEY_STATE).map(|e| e["KeyExisted"].as_bool() == Some(false)).unwrap_or(false);
    if created && key_is_empty(EDGE_POL_KEY) {
        match sys::reg_delete_key(EDGE_POL_KEY) {
            Ok(()) => log.w(Lvl::Set, format!("{EDGE_POL_KEY} : empty -> deleted (created by this card)")),
            Err(e) => log.w(Lvl::Warn, format!("{EDGE_POL_KEY} : empty, but could not be removed ({e})")),
        }
    } else if created && sys::key_exists(EDGE_POL_KEY) {
        log.w(Lvl::Info, format!("{EDGE_POL_KEY} still has other values or subkeys; kept"));
    }
    forget(EDGE_KEY_STATE);
}

fn verify_edge_pdf(log: &mut Log) {
    if sys::reg_get(EDGE_POL_CU_KEY, EDGE_PDF_NAME) == Cur::D(1) {
        log.w(Lvl::Warn, format!("[EdgePdf] {EDGE_POL_CU_KEY}\\{EDGE_PDF_NAME} = 1 (per-user policy turns the recommendations on). Check edge://policy after restarting Edge."));
    }
    log.w(Lvl::Info, "[EdgePdf] Edge lists this policy at edge://policy (restart Edge first). Microsoft says the policy does not apply to a profile signed in with a Microsoft account.");
}

// ---------------- Stop Adobe Acrobat's AcroTray (Acrobat Assistant) ----------------
// 1. Ends running AcroTray.exe processes.
// 2. Saves and removes every Run value (HKLM, WOW6432Node, HKCU) whose data starts AcroTray.exe, plus Startup-folder
//    shortcuts to AcroTray.exe (moved to a backup folder under C:\ProgramData\Win10Tweaks).
// 3. Blocks every launch of AcroTray.exe with an Image File Execution Options "Debugger" that points at the Windows
//    stub systray.exe, which does nothing and exits. This also stops relaunches by the Adobe right-click menu
//    handlers, Acrobat itself or an Adobe update that puts the Run entry back. AcroTray.exe itself is not renamed,
//    deleted or modified, so Windows Installer has no missing file to repair.
// Nothing else of Adobe is changed: Acrobat, its updater service and tasks keep working.

const ACRO_EXE: &str = "AcroTray.exe";
const ACRO_BACKUP_ID: &str = "ACROTRAY|StartupShortcuts";

fn acro_ifeo_key() -> &'static str {
    r"HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\AcroTray.exe"
}

fn acro_blocker() -> String {
    format!(r"{}\System32\systray.exe", sys::expand_env("%SystemRoot%"))
}

fn acro_backup_dir() -> PathBuf {
    root_dir().join("AcroTray-StartupBackup")
}

/// Debugger currently set on the AcroTray IFEO key, if any.
fn acro_ifeo_debugger() -> Option<String> {
    match sys::reg_get(acro_ifeo_key(), "Debugger") {
        Cur::S(s) => Some(s),
        Cur::Absent => None,
        other => Some(other.show()),
    }
}

fn acro_block_in_place() -> bool {
    acro_ifeo_debugger().is_some_and(|d| d.trim_matches('"').eq_ignore_ascii_case(&acro_blocker()))
}

fn acro_recorded() -> bool {
    let ifeo = format!("IFEO|{ACRO_EXE}");
    load_state().iter().any(|(k, e)| *k == ifeo || *k == ACRO_BACKUP_ID || (k.starts_with("RUN|") && e["Category"].as_str() == Some("AcroTray")))
}

/// Run values that start AcroTray.exe: (key, value name, kind, text).
fn acro_run_entries() -> Vec<(String, String, String, String)> {
    let mut out = vec![];
    for key in sys::ACRO_RUN_KEYS {
        for v in sys::reg_enum_raw(key) {
            let text = sys::raw_text(&v);
            if !v.name.is_empty() && text.to_ascii_lowercase().contains("acrotray.exe") {
                out.push((key.to_string(), v.name.clone(), v.kind.clone(), text));
            }
        }
    }
    out
}

fn acro_startup_dirs() -> Vec<PathBuf> {
    let mut v = vec![];
    if let Ok(pd) = std::env::var("ProgramData") {
        v.push(PathBuf::from(pd).join(r"Microsoft\Windows\Start Menu\Programs\StartUp"));
    }
    if let Some(prof) = sys::session_profile_dir() {
        v.push(prof.join(r"AppData\Roaming\Microsoft\Windows\Start Menu\Programs\Startup"));
    }
    if let Ok(appdata) = std::env::var("APPDATA") {
        let p = PathBuf::from(appdata).join(r"Microsoft\Windows\Start Menu\Programs\Startup");
        if !v.contains(&p) {
            v.push(p);
        }
    }
    v
}

/// Startup-folder shortcuts (.lnk) whose target text mentions AcroTray.exe.
fn acro_startup_links() -> Vec<PathBuf> {
    let mut out = vec![];
    for dir in acro_startup_dirs() {
        let Ok(rd) = std::fs::read_dir(&dir) else { continue };
        for e in rd.flatten() {
            let p = e.path();
            if !p.extension().is_some_and(|x| x.eq_ignore_ascii_case("lnk")) {
                continue;
            }
            let Ok(bytes) = std::fs::read(&p) else { continue };
            let ansi = String::from_utf8_lossy(&bytes).to_ascii_lowercase();
            let wide: Vec<u8> = bytes.chunks_exact(2).map(|c| if c[1] == 0 { c[0] } else { b'?' }).collect();
            let utf16 = String::from_utf8_lossy(&wide).to_ascii_lowercase();
            if ansi.contains("acrotray.exe") || utf16.contains("acrotray.exe") {
                out.push(p);
            }
        }
    }
    out
}

/// Scheduled tasks (task files) that mention AcroTray.exe. Reported only; the IFEO block covers them.
fn acro_tasks_mentioning() -> Vec<String> {
    fn walk(dir: &Path, out: &mut Vec<String>, depth: usize) {
        if depth > 6 {
            return;
        }
        let Ok(rd) = std::fs::read_dir(dir) else { return };
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                walk(&p, out, depth + 1);
            } else if let Ok(bytes) = std::fs::read(&p) {
                let wide: Vec<u8> = bytes.chunks_exact(2).map(|c| if c[1] == 0 { c[0] } else { b'?' }).collect();
                let text = format!("{} {}", String::from_utf8_lossy(&bytes), String::from_utf8_lossy(&wide)).to_ascii_lowercase();
                if text.contains("acrotray.exe") {
                    out.push(p.strip_prefix(dir_root()).map(|r| format!(r"\{}", r.display())).unwrap_or_else(|_| p.display().to_string()));
                }
            }
        }
    }
    fn dir_root() -> PathBuf {
        PathBuf::from(sys::expand_env(r"%SystemRoot%")).join(r"System32\Tasks")
    }
    let mut out = vec![];
    walk(&dir_root(), &mut out, 0);
    out
}

fn apply_acrotray(log: &mut Log) {
    if !sys::acrobat_installed() && !acro_recorded() {
        log.w(Lvl::Skip, "Adobe Acrobat / Acrobat Reader is not installed on this PC; nothing changed");
        return;
    }
    // 1. Running processes
    let (n, _, _) = sys::process_stats(ACRO_EXE);
    if n > 0 {
        let _ = sys::run("taskkill.exe", &["/F", "/IM", ACRO_EXE]);
        let (left, _, _) = sys::process_stats(ACRO_EXE);
        if left == 0 {
            log.w(Lvl::Set, format!("{ACRO_EXE} : {n} running -> ended"));
        } else {
            log.w(Lvl::Warn, format!("{ACRO_EXE} : {left} process(es) still running (could not be ended)"));
        }
    } else {
        log.w(Lvl::Skip, format!("{ACRO_EXE} was not running"));
    }
    // 2a. Run entries
    let runs = acro_run_entries();
    if runs.is_empty() {
        log.w(Lvl::Skip, "No Run entry starts AcroTray.exe");
    }
    for (key, name, kind, text) in runs {
        let target = format!("{key}\\{name}");
        let raw = sys::reg_enum_raw(&key).into_iter().find(|v| v.name == name);
        record_once(
            &format!("RUN|{key}|{name}"),
            obj(json!({"Category": "AcroTray", "Kind": "RunEntry", "Path": key, "Name": name, "ValueKind": kind,
                       "Value": text, "Hex": raw.as_ref().map(|v| hex_encode(&v.bytes))})),
        );
        match sys::reg_delete_value(&key, &name) {
            Ok(()) => log.w(Lvl::Set, format!("{target} : \"{text}\" ({kind}) -> <absent> (startup entry removed; original saved)")),
            Err(e) => log.error(Cat::AcroTray, &target, "couldn't remove", &e),
        }
    }
    // 2b. Startup-folder shortcuts
    let links = acro_startup_links();
    if !links.is_empty() {
        let backup = acro_backup_dir();
        let _ = std::fs::create_dir_all(&backup);
        let mut saved: Vec<Value> = load_state().get(ACRO_BACKUP_ID).and_then(|e| e["Files"].as_array().cloned()).unwrap_or_default();
        for p in links {
            let file = p.file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_default();
            let mut dest = backup.join(&file);
            let mut i = 1;
            while dest.exists() {
                dest = backup.join(format!("{i}-{file}"));
                i += 1;
            }
            match std::fs::rename(&p, &dest).or_else(|_| std::fs::copy(&p, &dest).and_then(|_| std::fs::remove_file(&p))) {
                Ok(()) => {
                    log.w(Lvl::Set, format!("Startup shortcut {} : moved to {} (backup)", p.display(), dest.display()));
                    saved.push(json!({"From": p.display().to_string(), "Backup": dest.display().to_string()}));
                }
                Err(e) => log.error(Cat::AcroTray, &p.display().to_string(), "couldn't move the Startup shortcut", &e),
            }
        }
        let mut st = load_state();
        st.insert(ACRO_BACKUP_ID.into(), json!({"Category": "AcroTray", "Kind": "StartupShortcuts", "Files": saved, "RecordedAt": chrono::Local::now().format("%Y-%m-%dT%H:%M:%S").to_string()}));
        save_state(&st);
    }
    // 3. IFEO block
    let key = acro_ifeo_key();
    let blocker = acro_blocker();
    if !Path::new(&blocker).is_file() {
        log.w(Lvl::Warn, format!("{blocker} was not found; the launch block is still written, but check it on this PC"));
    }
    if acro_block_in_place() {
        log.w(Lvl::Skip, format!("{key}\\Debugger already = {blocker}"));
    } else {
        let existed = sys::key_exists(key);
        let prev = sys::reg_enum_raw(key).into_iter().find(|v| v.name.eq_ignore_ascii_case("Debugger"));
        record_once(
            &format!("IFEO|{ACRO_EXE}"),
            obj(json!({"Category": "AcroTray", "Kind": "IfeoDebugger", "Path": key, "KeyExisted": existed,
                       "DebuggerExisted": prev.is_some(), "DebuggerKind": prev.as_ref().map(|v| v.kind.clone()),
                       "Debugger": prev.as_ref().map(sys::raw_text), "Hex": prev.as_ref().map(|v| hex_encode(&v.bytes))})),
        );
        let before = acro_ifeo_debugger().map(|d| format!("\"{d}\"")).unwrap_or_else(|| "<absent>".into());
        match sys::reg_set_string(key, "Debugger", &blocker) {
            Ok(()) => log.w(Lvl::Set, format!("{key}\\Debugger : {before} -> \"{blocker}\" (AcroTray.exe launches are redirected to the do-nothing stub)")),
            Err(e) => log.error(Cat::AcroTray, &format!("{key}\\Debugger"), "couldn't write", &e),
        }
    }
    let tasks = acro_tasks_mentioning();
    if !tasks.is_empty() {
        log.w(Lvl::Info, format!("Scheduled task(s) mentioning AcroTray.exe: {}. They are left alone; the launch block stops AcroTray.exe if a task starts it.", tasks.join(", ")));
    }
    log.w(Lvl::Info, "Adobe Acrobat itself, its updater and its services are not changed. Features that use the AcroTray helper (some PDF conversion / tray actions) may not work while it is blocked.");
}

fn revert_acrotray(log: &mut Log) {
    let st = load_state();
    // Run entries
    let mut any = false;
    for (id, e) in st.iter().filter(|(k, e)| k.starts_with("RUN|") && e["Category"].as_str() == Some("AcroTray")) {
        any = true;
        let (key, name) = (e["Path"].as_str().unwrap_or(""), e["Name"].as_str().unwrap_or(""));
        let target = format!("{key}\\{name}");
        let kind = e["ValueKind"].as_str().unwrap_or("String");
        let cur = sys::reg_get(key, name);
        if cur != Cur::Absent {
            log.w(Lvl::Skip, format!("{target} exists again (now {}); left alone", cur.show()));
            forget(id);
            continue;
        }
        let r = match e["Hex"].as_str().and_then(hex_decode) {
            Some(bytes) => sys::reg_set_raw(key, name, kind, &bytes),
            None => sys::reg_set_string(key, name, e["Value"].as_str().unwrap_or("")),
        };
        match r {
            Ok(()) => {
                log.w(Lvl::Set, format!("{target} : <absent> -> \"{}\" ({kind}) [original restored]", e["Value"].as_str().unwrap_or("")));
                forget(id);
            }
            Err(x) => log.error(Cat::AcroTray, &target, "couldn't restore", &x),
        }
    }
    if !any {
        log.w(Lvl::Skip, "No AcroTray Run entry was removed by this app");
    }
    // Startup shortcuts
    if let Some(e) = st.get(ACRO_BACKUP_ID) {
        for f in e["Files"].as_array().cloned().unwrap_or_default() {
            let (from, backup) = (f["From"].as_str().unwrap_or("").to_string(), f["Backup"].as_str().unwrap_or("").to_string());
            if !Path::new(&backup).is_file() {
                log.w(Lvl::Warn, format!("Startup shortcut backup {backup} is missing; {from} not restored"));
            } else if Path::new(&from).exists() {
                log.w(Lvl::Skip, format!("{from} exists again; backup kept at {backup}"));
            } else {
                match std::fs::rename(&backup, &from).or_else(|_| std::fs::copy(&backup, &from).and_then(|_| std::fs::remove_file(&backup))) {
                    Ok(()) => log.w(Lvl::Set, format!("Startup shortcut {from} : restored")),
                    Err(x) => log.error(Cat::AcroTray, &from, "couldn't restore the Startup shortcut", &x),
                }
            }
        }
        forget(ACRO_BACKUP_ID);
        let _ = std::fs::remove_dir(acro_backup_dir());
    }
    // IFEO block
    let key = acro_ifeo_key();
    let id = format!("IFEO|{ACRO_EXE}");
    match st.get(&id) {
        Some(e) => {
            if e["DebuggerExisted"].as_bool() == Some(true) {
                let kind = e["DebuggerKind"].as_str().unwrap_or("String");
                let r = match e["Hex"].as_str().and_then(hex_decode) {
                    Some(b) => sys::reg_set_raw(key, "Debugger", kind, &b),
                    None => sys::reg_set_string(key, "Debugger", e["Debugger"].as_str().unwrap_or("")),
                };
                match r {
                    Ok(()) => log.w(Lvl::Set, format!("{key}\\Debugger : restored original")),
                    Err(x) => log.error(Cat::AcroTray, key, "couldn't restore", &x),
                }
            } else {
                if acro_ifeo_debugger().is_some() {
                    match sys::reg_delete_value(key, "Debugger") {
                        Ok(()) => log.w(Lvl::Set, format!("{key}\\Debugger : removed (was not set before)")),
                        Err(x) => log.error(Cat::AcroTray, key, "couldn't remove", &x),
                    }
                }
                if e["KeyExisted"].as_bool() != Some(true) && key_is_empty(key) {
                    match sys::reg_delete_key(key) {
                        Ok(()) => log.w(Lvl::Set, format!("{key} : empty -> deleted (created by this app)")),
                        Err(x) => log.w(Lvl::Warn, format!("{key} : empty, but could not be removed ({x})")),
                    }
                }
            }
            forget(&id);
        }
        None => {
            if acro_block_in_place() {
                match sys::reg_delete_value(key, "Debugger") {
                    Ok(()) => log.w(Lvl::Set, format!("{key}\\Debugger : removed [no recorded original; it was this app's block]")),
                    Err(x) => log.error(Cat::AcroTray, key, "couldn't remove", &x),
                }
                if key_is_empty(key) {
                    let _ = sys::reg_delete_key(key);
                }
            } else {
                log.w(Lvl::Skip, format!("{key}\\Debugger not set by this app; left alone"));
            }
        }
    }
    log.w(Lvl::Info, "AcroTray starts again at the next sign-in (or when Acrobat starts it).");
}

fn verify_acrotray(log: &mut Log, ctx: ViewCtx) {
    if !Cat::AcroTray.is_visible(ctx) {
        return;
    }
    let runs = acro_run_entries();
    if runs.is_empty() {
        log.w(Lvl::Pass, "[AcroTray] No Run entry starts AcroTray.exe");
    } else {
        for (k, n, _, t) in runs {
            log.w(Lvl::Fail, format!("[AcroTray] {k}\\{n} starts AcroTray.exe (\"{t}\")"));
        }
    }
    let links = acro_startup_links();
    if links.is_empty() {
        log.w(Lvl::Pass, "[AcroTray] No Startup-folder shortcut starts AcroTray.exe");
    } else {
        for p in links {
            log.w(Lvl::Fail, format!("[AcroTray] Startup shortcut {} starts AcroTray.exe", p.display()));
        }
    }
    let dbg = acro_ifeo_debugger();
    if acro_block_in_place() {
        log.w(Lvl::Pass, format!("[AcroTray] {}\\Debugger = {} (launches blocked)", acro_ifeo_key(), acro_blocker()));
    } else {
        log.w(Lvl::Fail, format!("[AcroTray] {}\\Debugger is {} (launch block not in place)", acro_ifeo_key(), dbg.map(|d| format!("\"{d}\"")).unwrap_or_else(|| "<absent>".into())));
    }
    let (n, _, _) = sys::process_stats(ACRO_EXE);
    if n == 0 {
        log.w(Lvl::Pass, "[AcroTray] AcroTray.exe is not running");
    } else {
        log.w(Lvl::Fail, format!("[AcroTray] AcroTray.exe is running ({n} process(es)); Apply this card again to end it"));
    }
}

fn maybe_restart_explorer(log: &mut Log, cats: &[Cat], o: Opts) {
    if !o.restart_explorer {
        return;
    }
    if !cats.iter().any(|c| c.wants_explorer_restart()) {
        return;
    }
    match sys::restart_explorer() {
        Ok(()) => {
            log.w(Lvl::Set, "Explorer : running -> restarted (optional Apply option)");
            if sys::is_admin() {
                log.w(Lvl::Info, "This app is running as Administrator, so Explorer may have come back elevated. If that causes trouble, sign out or start Explorer from the Task Manager.");
            }
        }
        Err(e) => log.w(Lvl::Warn, format!("Explorer could not be restarted automatically ({e})")),
    }
}


pub fn apply(log: &mut Log, cats: &[Cat], o: Opts) {
    log.w(Lvl::Info, format!("OS: {}", sys::os_summary()));
    log.w(Lvl::Info, LOG_LEGEND);
    if cats.contains(&Cat::Updates) {
        log.w(Lvl::Warn, SECURITY_NOTE);
    }
    if o.restore_point && !restore_point(log) {
        log.error_opt(None, "a System Restore point", "couldn't create", "Aborted: no restore point. Untick 'Create restore point' to proceed without one.");
        log.done("Apply aborted");
        return;
    }
    for c in Cat::ALL {
        if !cats.contains(&c) {
            continue;
        }
        log.w(Lvl::Info, format!("----- {} -----", c.title()));
        match c {
            Cat::Cleanup => cleanup(log, o.force_cleanup, cats.contains(&Cat::Updates) && !o.policy_only),
            Cat::Updates => apply_updates(log, o.policy_only),
            Cat::Notifications => {
                apply_reg(log, c);
                for (p, n, s) in list_tasks(r"\Microsoft\Windows\UpdateOrchestrator\") {
                    if n == "USO_UxBroker" {
                        disable_task(log, &p, &n, &s, c, false);
                    }
                }
            }
            Cat::BlockWin11 => {
                if !sys::os_summary().contains("build 19045.") {
                    log.w(Lvl::Warn, "Not build 19045 (22H2): pinning to 22H2 means WU would offer 22H2 if updates are re-enabled.");
                }
                apply_reg(log, c);
            }
            Cat::Copilot => copilot(log, o.keep_m365),
            Cat::Spotlight => {
                apply_reg(log, c);
                log.w(Lvl::Warn, "Win10 lock-screen Weather/Daily Wonder cards: no documented registry switch. Settings > Personalization > Lock screen: Background = Windows spotlight, status/widget app = None, then Background = Picture.");
                log.w(Lvl::Info, "Sign out or restart Explorer to see taskbar changes.");
            }
            Cat::StartSearch => {
                apply_reg(log, c);
                log.w(Lvl::Info, "Sign out or restart Explorer to see the change in Start search. Local search of apps, settings and files is not turned off.");
            }
            Cat::Scoobe => {
                apply_reg(log, c);
                log.w(Lvl::Info, "The 'Let's finish setting up your device' prompt may already be on screen; it should stay away after a sign-out or the next time Windows would have shown it.");
            }
            Cat::GodMode => godmode(log),
            Cat::PinWin11 => apply_pin_version(log),
            Cat::ExcludeDrivers | Cat::PauseUpdates | Cat::StartLeft | Cat::TaskbarSearch | Cat::TaskView | Cat::StartReco | Cat::TaskbarCombine | Cat::EndTask | Cat::SnapFlyout | Cat::ExplorerThisPC | Cat::ExplorerGallery | Cat::AccountNags | Cat::LocalAccount | Cat::Recall | Cat::AdvertisingId | Cat::LastActiveClick => {
                apply_reg(log, c);
            }
            Cat::BlackTaskbar => apply_black_taskbar(log),
            Cat::AiHost => apply_ai_host(log),
            Cat::ChromeAI => apply_chrome_ai(log),
            Cat::AcroTray => apply_acrotray(log),
            Cat::EdgePdf => apply_edge_pdf(log),
            Cat::UnifiedMemory => unified_memory_report(log, ViewCtx { build: sys::os_build(), expert: true, home: sys::is_home_edition(), recall: sys::recall_present(), ai_host: sys::ai_host_present(), unified_memory: sys::unified_memory_present(), chrome: sys::chrome_installed(), acrobat: sys::acrobat_installed() || acro_recorded() }),
            Cat::MenuDelay => {
                apply_reg(log, c);
                log.w(Lvl::Info, "Sign out and back in for the new menu delay to take effect.");
            }
            Cat::ClassicMenu => apply_classic_menu(log),
            Cat::ZipFolders => apply_zip_folders(log),
            Cat::OneDrive => {} // never via Apply: only the OneDrive wizard (Cat::ALL excludes it)
        }
    }
    maybe_restart_explorer(log, cats, o);
    let e = log.errors;
    if e == 0 {
        log.w(Lvl::Info, "Apply finished. Everything worked. Reboot, then Verify.");
    } else {
        log.w(Lvl::Warn, format!("Apply finished with {}. Reboot, then Verify.", problem::problems_phrase(e)));
    }
    log.emit_summary("Apply finished");
    log.done("Apply finished");
}


fn package_not_found(msg: &str) -> bool {
    let m = msg.to_ascii_lowercase();
    m.contains("0x80073cf1") || m.contains("package was not found")
}

/// List Appx packages that are actually installed for some user, skipping stale catalog leftovers.
fn list_installed_appx(name: &str) -> Vec<String> {
    let (_, out) = sys::ps(&format!(
        "Get-AppxPackage -AllUsers -Name {n} -ErrorAction SilentlyContinue | ForEach-Object {{            $full=$_.PackageFullName; $states=@();            try {{ $states=@($_.PackageUserInformation | ForEach-Object {{ [string]$_.InstallState }}) }} catch {{}};            $ok=$states | Where-Object {{ $_ -match 'Installed' }};            $loc=$_.InstallLocation;            if($ok){{ $full }} elseif($loc -and (Test-Path -LiteralPath $loc)){{ $full }}          }}",
        n = sys::ps_quote(name)
    ));
    out.lines().map(|l| l.trim().to_string()).filter(|l| l.starts_with(name)).collect()
}

fn copilot(log: &mut Log, keep_m365: bool) {
    apply_reg(log, Cat::Copilot);
    for p in COPILOT_PROCS {
        let (ok, _) = sys::run("taskkill.exe", &["/F", "/IM", p]);
        if ok {
            log.w(Lvl::Set, format!("Process {p} : running -> killed"));
        }
    }
    let mut pkgs = vec![PKG_COPILOT];
    if !keep_m365 {
        pkgs.push(PKG_M365);
    }
    for (name, family) in pkgs {
        let full = list_installed_appx(name);
        if full.is_empty() {
            log.w(Lvl::Skip, format!("Appx {name} not installed for any user"));
        }
        for f in full {
            let (ok, o1) = sys::ps(&format!("Remove-AppxPackage -Package {} -AllUsers", sys::ps_quote(&f)));
            if ok {
                log.w(Lvl::Set, format!("Appx {f} : installed -> removed (all users)"));
                continue;
            }
            if package_not_found(&o1) {
                log.w(Lvl::Skip, format!("Appx {f} : old leftover entry, nothing to remove"));
                continue;
            }
            let (ok2, o2) = sys::ps(&format!("Remove-AppxPackage -Package {}", sys::ps_quote(&f)));
            if ok2 {
                log.w_detail(
                    Lvl::Set,
                    format!("Appx {f} : installed -> removed for the current user (could not remove it for every account; that is often normal)"),
                    o1.lines().next().map(|s| s.to_string()),
                );
            } else if package_not_found(&o2) {
                log.w(Lvl::Skip, format!("Appx {f} : old leftover entry, nothing to remove"));
            } else {
                log.error(Cat::Copilot, &f, "couldn't remove", &o2);
            }
        }
        let (_, out) = sys::ps(&format!(
            "Get-AppxProvisionedPackage -Online | Where-Object {{ $_.DisplayName -eq {} }} | ForEach-Object {{ $_.PackageName }}",
            sys::ps_quote(name)
        ));
        for pn in out.lines().map(str::trim).filter(|l| l.starts_with(name)) {
            let (ok, o) = sys::ps(&format!("Remove-AppxProvisionedPackage -Online -PackageName {} | Out-Null", sys::ps_quote(pn)));
            if ok {
                log.w(Lvl::Set, format!("Provisioned {pn} : present -> removed"));
            } else {
                log.error(Cat::Copilot, pn, "couldn't remove the provisioned package", &o);
            }
        }
        let k = format!(r"{DEPROV_ROOT}\{family}");
        if sys::key_exists(&k) {
            log.w(Lvl::Skip, format!("{k} already exists"));
        } else {
            record_once(&format!("KEY|{k}"), obj(json!({"Category": "Copilot", "Kind": "RegistryKey", "Path": k, "Existed": false})));
            match sys::reg_create_key(&k) {
                Ok(()) => log.w(Lvl::Set, format!("{k} : <absent> -> key created (blocks reinstall on update)")),
                Err(e) => log.error(Cat::Copilot, &k, "couldn't create the block-reinstall key", &e),
            }
        }
    }
    log.w(Lvl::Info, "Restart Explorer or sign out for the taskbar button change.");
}

fn godmode_path() -> PathBuf {
    sys::desktop_dir().join(GODMODE_NAME)
}

fn godmode_dirs() -> Vec<PathBuf> {
    let mut dirs = vec![sys::desktop_dir()];
    let public = sys::public_desktop_dir();
    if public != dirs[0] {
        dirs.push(public);
    }
    dirs
}

fn existing_godmode_folders() -> Vec<PathBuf> {
    find_godmode_folders(&godmode_dirs())
}

fn godmode(log: &mut Log) {
    let found = existing_godmode_folders();
    if !found.is_empty() {
        for p in found {
            log.w(Lvl::Skip, format!("already present: {}", p.display()));
        }
        return;
    }
    let p = godmode_path();
    match std::fs::create_dir(&p) {
        Ok(()) => {
            record_once(&format!("GODMODE|{}", p.display()), obj(json!({"Category": "GodMode", "Kind": "Folder", "Path": p.display().to_string(), "Existed": false})));
            log.w(Lvl::Set, format!("{} : <absent> -> created", p.display()));
        }
        Err(e) => log.error(Cat::GodMode, "the God Mode folder", "couldn't create", &e),
    }
}

fn revert_godmode(log: &mut Log) {
    let st = load_state();
    let ids: Vec<String> = st.keys().filter(|k| k.starts_with("GODMODE|")).cloned().collect();
    if ids.is_empty() {
        log.w(Lvl::Skip, "No God Mode folder recorded by this app; a user-made folder is left alone.");
        return;
    }
    for id in ids {
        let path = st.get(&id).and_then(|e| e.get("Path")).and_then(|v| v.as_str()).unwrap_or("").to_string();
        let p = PathBuf::from(&path);
        let name = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        if !is_godmode_name(&name) {
            log.w(Lvl::Warn, format!("Recorded God Mode path is not a God Mode folder; left alone: {path}"));
            forget(&id);
            continue;
        }
        if p.is_dir() {
            match std::fs::remove_dir_all(&p) {
                Ok(()) => log.w(Lvl::Set, format!("{} : present -> removed (created by this app)", p.display())),
                Err(e) => log.error(Cat::GodMode, "the God Mode folder", "couldn't remove", &e),
            }
        } else {
            log.w(Lvl::Skip, format!("{} not present", p.display()));
        }
        forget(&id);
    }
}

fn service_status(name: &str) -> String {
    let (_, out) = sys::ps(&format!("(Get-Service -Name {} -ErrorAction SilentlyContinue).Status", sys::ps_quote(name)));
    out.trim().to_string()
}

fn cleanup(log: &mut Log, force: bool, leave_wu_stopped: bool) {
    let mut pending = vec![];
    if sys::key_exists(r"HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\WindowsUpdate\Auto Update\RebootRequired") {
        pending.push("WindowsUpdate RebootRequired");
    }
    if sys::key_exists(r"HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Component Based Servicing\RebootPending") {
        pending.push("CBS RebootPending");
    }
    if service_status("TrustedInstaller") == "Running" {
        pending.push("TrustedInstaller running (servicing in progress)");
    }
    if !pending.is_empty() {
        if !force {
            log.w(Lvl::Warn, format!("Cleanup refused: {}. Reboot first (or tick 'Force cleanup').", pending.join("; ")));
            return;
        }
        log.w(Lvl::Warn, format!("Force cleanup despite: {}", pending.join("; ")));
    }
    let mut was_running = vec![];
    for s in ["wuauserv", "bits"] {
        let st = service_status(s);
        if st.is_empty() || st == "Stopped" {
            continue;
        }
        if st == "Running" {
            was_running.push(s);
        }
        let (ok, out) = sys::ps(&format!("Stop-Service -Name {} -Force", sys::ps_quote(s)));
        if ok {
            log.w(Lvl::Set, format!("Service {s} : {st} -> Stopped"));
        } else {
            log.error(Cat::Cleanup, s, "couldn't stop", &format!("{}. Cleanup aborted.", out.lines().next().unwrap_or("")));
            return;
        }
    }
    let win = std::env::var("WINDIR").unwrap_or_else(|_| r"C:\Windows".into());
    let sd = PathBuf::from(win).join("SoftwareDistribution");
    // The ONLY three targets. Nothing else in SoftwareDistribution is touched.
    for dir in ["Download", "PostRebootEventCache.V2"] {
        let d = sd.join(dir);
        let Ok(rd) = std::fs::read_dir(&d) else {
            log.w(Lvl::Skip, format!("{} not present", d.display()));
            continue;
        };
        let (mut n, mut bytes, mut failed) = (0usize, 0u64, 0usize);
        for e in rd.flatten() {
            let p = e.path();
            bytes += dir_size(&p);
            let r = if p.is_dir() { std::fs::remove_dir_all(&p) } else { std::fs::remove_file(&p) };
            match r {
                Ok(()) => n += 1,
                Err(err) => {
                    failed += 1;
                    log.w(Lvl::Warn, format!("{} : {err}", p.display()));
                }
            }
        }
        if n == 0 && failed == 0 {
            log.w(Lvl::Skip, format!("{} already empty", d.display()));
        } else {
            log.w(Lvl::Set, format!("{}\\* : {n} items / {:.1} MB -> deleted ({failed} failed)", d.display(), bytes as f64 / 1048576.0));
        }
    }
    let f = sd.join("ReportingEvents.log");
    if let Ok(m) = std::fs::metadata(&f) {
        match std::fs::remove_file(&f) {
            Ok(()) => log.w(Lvl::Set, format!("{} : {} bytes -> deleted", f.display(), m.len())),
            Err(e) => log.error(Cat::Cleanup, "ReportingEvents.log", "couldn't delete", &e),
        }
    } else {
        log.w(Lvl::Skip, format!("{} not present", f.display()));
    }
    let kill_in_force = temp_allow_state().is_none() && mode_policy_only() == Some(false);
    for s in ["wuauserv", "bits"] {
        let leave_down = s == "wuauserv" && (leave_wu_stopped || svc_start("wuauserv") == Some(4) || kill_in_force);
        if leave_down {
            log.w(Lvl::Skip, format!("Service {s} left stopped (Windows Update kill is in force; cleanup does not change Start or restart wuauserv)"));
            continue;
        }
        if was_running.contains(&s) {
            let (ok, out) = sys::ps(&format!("Start-Service -Name {}", sys::ps_quote(s)));
            if ok {
                log.w(Lvl::Set, format!("Service {s} : Stopped -> Running"));
            } else {
                log.w(Lvl::Warn, format!("Service {s} : could not restart ({})", out.lines().next().unwrap_or("")));
            }
        } else {
            log.w(Lvl::Skip, format!("Service {s} was not running before; left stopped"));
        }
    }
}

fn dir_size(p: &std::path::Path) -> u64 {
    if p.is_file() {
        return std::fs::metadata(p).map(|m| m.len()).unwrap_or(0);
    }
    std::fs::read_dir(p).map(|rd| rd.flatten().map(|e| dir_size(&e.path())).sum()).unwrap_or(0)
}

// ---------------- verify (read-only) ----------------
pub fn verify(log: &mut Log, ctx: ViewCtx) {
    let os = sys::os_summary();
    log.w(Lvl::Info, format!("OS: {os}"));
    if ctx.is_windows_11() {
        log.w(Lvl::Info, format!("OS is Windows 11 (build {})", ctx.build));
    } else if os.contains("| 22H2 |") {
        log.w(Lvl::Pass, "OS version 22H2");
    } else {
        log.warn_v("OS is not 22H2; kit targets Windows 10 22H2 or Windows 11");
    }
    let mode = mode_policy_only();
    let hard = mode != Some(true);
    let temp = temp_allow_state();
    match (&temp, mode) {
        (Some(t), _) => log.warn_v(format!(
            "[Updates] UPDATES TEMPORARILY ALLOWED since {} ({}) - lifted items below are expected off; click Restore update kill",
            t.since,
            t.expires.map(|e| format!("auto-restore {}", e.format(TS))).unwrap_or("until Restore".into())
        )),
        (None, Some(true)) => log.w(Lvl::Info, "[Updates] Last apply used 'policy only': hard-kill items are reported as SKIP"),
        (None, None) => log.w(Lvl::Info, "[Updates] No Updates apply recorded by this kit"),
        _ => {}
    }
    let od_applied = crate::onedrive::removal_recorded();
    for it in REG {
        if !it.cat.is_visible(ctx) {
            continue;
        }
        let cur = sys::reg_get(it.path, it.name);
        let t = format!("[{}] {}\\{}", it.cat.id(), it.path, it.name);
        if it.min_build > 0 && sys::os_build() < it.min_build {
            log.w(Lvl::Skip, format!("{t} is for Windows 11; not checked on this PC (build {})", sys::os_build()));
            continue;
        }
        if it.covered_by.is_some() {
            // The covering policy is verified as its own catalog item. This per-user value is often locked by Windows.
            log.w(Lvl::Skip, format!("{t} not checked (Windows may lock this value; the matching policy is the one that matters)"));
            continue;
        }
        if it.level == Level::Hard && !hard {
            log.w(Lvl::Skip, format!("{t} (hard kill; not used in policy-only mode) now {}", cur.show()));
            continue;
        }
        if it.cat == Cat::OneDrive && !od_applied {
            continue; // reported by the OneDrive section below
        }
        let lifted = temp.is_some() && it.cat == Cat::Updates && TEMP_LIFT_REG.contains(&it.name);
        if matches(&cur, it.val) {
            if it.level == Level::BestEffort {
                log.warn_v(format!("{t} = {} (set; Microsoft scopes this to another edition/OS, may be ignored)", it.val.text()));
            } else {
                log.w(Lvl::Pass, format!("{t} = {}", it.val.text()));
            }
        } else if lifted {
            log.warn_v(format!("{t} lifted by temporary allow (now {})", cur.show()));
        } else {
            log.w(Lvl::Fail, format!("{t} expected {}, found {}", it.val.text(), cur.show()));
        }
    }
    if Cat::Updates.is_visible(ctx) {
    for (s, _, _) in SERVICES {
        let lifted = temp.is_some() && TEMP_LIFT_SERVICES.contains(s);
        match svc_start(s) {
            None if *s == "uhssvc" => log.w(Lvl::Pass, format!("[Updates] Service {s} not installed (nothing to disable)")),
            None => log.warn_v(format!("[Updates] Service {s} not present")),
            Some(4) => log.w(Lvl::Pass, format!("[Updates] Service {s} Start=4 (Disabled), status={}", service_status(s))),
            Some(v) if !hard => log.w(Lvl::Skip, format!("[Updates] Service {s} Start={v} (policy-only mode)")),
            Some(v) if lifted => log.warn_v(format!("[Updates] Service {s} Start={v}, status={} (temporarily allowed)", service_status(s))),
            Some(v) => {
                let reset = load_state().contains_key(&format!("SVC|{s}"));
                let hint = if reset { "Windows reset this after Apply; re-run Apply > Updates" } else { "expected 4; re-run Apply > Updates" };
                log.w(Lvl::Fail, format!("[Updates] Service {s} Start={v}, status={} ({hint})", service_status(s)));
            }
        }
    }
    if hard {
        for name in LOCK_SERVICES {
            let k = svc_key(name);
            match sys::key_sddl(&k) {
                Ok(sd) if lock_in_place(&sd) => log.w(Lvl::Pass, format!("[Updates] {k} locked (owner Administrators, SYSTEM may not set values)")),
                Ok(sd) => log.w(Lvl::Fail, format!("[Updates] {k} not locked: {sd}")),
                Err(e) if svc_start(name).is_none() => log.warn_v(format!("[Updates] {k}: {e}")),
                Err(e) => log.warn_v(format!("[Updates] {k}: could not read the ACL ({e}); not counted as missing")),
            }
        }
        let fwq = fw_inventory();
        for s in FW_SERVICES {
            let n = format!("{FW_PREFIX}{s}");
            if svc_start(s).is_none() {
                continue;
            }
            match &fwq {
                FwQuery::Unavailable(e) => log.warn_v(format!("[Updates] Firewall {n}: could not be read ({}); not counted as missing", e.lines().next().unwrap_or(""))),
                FwQuery::Ok(out) if fw_rule_present(out, &n) => log.w(Lvl::Pass, format!("[Updates] Firewall {n}: outbound block enabled")),
                FwQuery::Ok(_) if temp.is_some() => log.warn_v(format!("[Updates] Firewall {n}: absent (temporarily allowed)")),
                FwQuery::Ok(_) => log.w(Lvl::Fail, format!("[Updates] Firewall {n}: missing")),
            }
            // Service-scoped firewall rules match the service SID; a service with ServiceSidType 0 has none.
            if !matches!(sys::reg_get(&svc_key(s), "ServiceSidType"), Cur::D(1) | Cur::D(3)) {
                log.warn_v(format!("[Updates] {s} has no service SID (ServiceSidType 0): its firewall rule may not match; disabled service + no-connect policies still apply"));
            }
        }
    }

    for f in UPDATE_TASK_FOLDERS {
        for (p, n, s) in list_tasks(f) {
            if s == "Disabled" {
                log.w(Lvl::Pass, format!("[Updates] Task {p}{n} Disabled"));
            } else {
                log.warn_v(format!("[Updates] Task {p}{n} {s} (refused even as SYSTEM, or policy-only; harmless while the update services are Start=4)"));
            }
        }
    }
    let (ok, nl) = sys::ps("(New-Object -ComObject Microsoft.Update.AutoUpdate).Settings.NotificationLevel");
    match (ok, nl.trim()) {
        (true, "1") => log.w(Lvl::Info, "[Updates] WU agent NotificationLevel = 1 (informational; the app does not set this and does not count it)"),
        (true, v) => log.warn_v(format!("[Updates] WU agent NotificationLevel = {v} (1 = disabled; informational — the app does not set this, not counted)")),
        _ => log.warn_v("[Updates] WU agent NotificationLevel: could not query (not counted)"),
    }
    }
    if Cat::Copilot.is_visible(ctx) {
    let (_, out) = sys::ps("Get-AppxPackage -AllUsers -Name '*Copilot*' | ForEach-Object { $_.PackageFullName }");
    let pk: Vec<&str> = out.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
    if pk.is_empty() {
        log.w(Lvl::Pass, "[Copilot] Get-AppxPackage -AllUsers *Copilot*: none");
    } else {
        log.w(Lvl::Fail, format!("[Copilot] Installed: {}", pk.join(", ")));
    }
    let (_, out) = sys::ps("Get-AppxPackage -AllUsers -Name 'Microsoft.MicrosoftOfficeHub' | ForEach-Object { $_.PackageFullName }");
    if out.trim().is_empty() {
        log.w(Lvl::Pass, "[Copilot] Microsoft.MicrosoftOfficeHub not installed");
    } else {
        log.warn_v("[Copilot] Microsoft.MicrosoftOfficeHub installed (expected if 'keep Microsoft 365 app')");
    }
    let (_, out) = sys::ps("Get-AppxProvisionedPackage -Online | Where-Object { $_.DisplayName -like '*Copilot*' } | ForEach-Object { $_.PackageName }");
    if out.trim().is_empty() {
        log.w(Lvl::Pass, "[Copilot] No provisioned *Copilot* package");
    } else {
        log.w(Lvl::Fail, format!("[Copilot] Provisioned: {}", out.trim()));
    }
    for (_, fam) in [PKG_COPILOT, PKG_M365] {
        let k = format!(r"{DEPROV_ROOT}\{fam}");
        if sys::key_exists(&k) {
            log.w(Lvl::Pass, format!("[Copilot] {k} present"));
        } else if fam.contains("OfficeHub") {
            log.warn_v(format!("[Copilot] {k} absent (expected if 'keep Microsoft 365 app')"));
        } else {
            log.w(Lvl::Fail, format!("[Copilot] {k} absent"));
        }
    }
    let (_, out) = sys::run("tasklist.exe", &["/FO", "CSV", "/NH"]);
    let running: Vec<&&str> = COPILOT_PROCS.iter().filter(|p| out.to_ascii_lowercase().contains(&format!("\"{}\"", p.to_ascii_lowercase()))).collect();
    if running.is_empty() {
        log.w(Lvl::Pass, "[Copilot] No Copilot process running");
    } else {
        log.w(Lvl::Fail, format!("[Copilot] Running: {running:?}"));
    }
    }
    if Cat::GodMode.is_visible(ctx) {
    let found = existing_godmode_folders();
    if found.is_empty() {
        log.w(Lvl::Fail, "[GodMode] no God Mode folder on the Desktop or Public Desktop");
    } else {
        for p in found {
            log.w(Lvl::Pass, format!("[GodMode] {} exists", p.display()));
        }
    }
    }
    crate::onedrive::verify_status(log, false);
    let (_, hf) = sys::ps("Get-HotFix | Sort-Object InstalledOn -Descending | Select-Object -First 5 | ForEach-Object { \"$($_.HotFixID)  $($_.Description)  $($_.InstalledOn)\" }");
    log.w(Lvl::Info, "Last 5 updates (Get-HotFix):");
    for l in hf.lines() {
        log.w(Lvl::Info, format!("  {}", l.trim()));
    }
    log.w(Lvl::Info, "gpresult /r lists GPOs only; registry-written local policy will not appear there as an applied GPO.");
    if Cat::PinWin11.is_visible(ctx) {
        let t = format!("[{}] {WU_POL}\\{PIN_INFO}", Cat::PinWin11.id());
        if pin_info_matches() {
            log.w(Lvl::Pass, format!("{t} = {}", sys::reg_get(WU_POL, PIN_INFO).show()));
        } else {
            log.w(Lvl::Fail, format!("{t} now {}", sys::reg_get(WU_POL, PIN_INFO).show()));
        }
    }
    if Cat::ClassicMenu.is_visible(ctx) {
        if classic_menu_ok() {
            log.w(Lvl::Pass, "[ClassicMenu] both per-user InprocServer32 keys are present (empty default)");
        } else {
            log.w(Lvl::Fail, "[ClassicMenu] the classic context-menu keys are not in place");
        }
    }
    if Cat::ZipFolders.is_visible(ctx) {
        if zip_folders_ok() {
            log.w(Lvl::Pass, "[ZipFolders] per-user CompressedFolder CLSID override is in place");
        } else {
            log.w(Lvl::Fail, "[ZipFolders] the per-user zip-folder override is not in place");
        }
    }
    if Cat::BlackTaskbar.is_visible(ctx) {
        let t = format!("[BlackTaskbar] {ACCENT_KEY}\\{ACCENT_PALETTE}");
        if black_taskbar_palette_ok() {
            log.w(Lvl::Pass, format!("{t} entries 4-6 (Start and taskbar shades) are black"));
        } else {
            log.w(Lvl::Fail, format!("{t} entries 4-6 are not black (now {})", sys::reg_get(ACCENT_KEY, ACCENT_PALETTE).show()));
        }
    }
    verify_ai_host(log, ctx);
    unified_memory_report(log, ctx);
    verify_chrome_ai(log, ctx);
    verify_acrotray(log, ctx);
    verify_edge_pdf(log);
    let [p, f, w] = log.counts;
    log.w(Lvl::Info, format!("PASS {p}  FAIL {f}  WARN {w}"));
    log.done(format!("Verify: PASS {p} FAIL {f} WARN {w}"));
}

// ---------------- already-applied check (read-only) ----------------
/// What one catalog registry value tells the launch check. `None` = not a check (skipped, exactly like Verify).
pub(crate) fn reg_check(it: &RegItem, cur: &Cur, build: u32, hard: bool) -> Option<bool> {
    if it.min_build > 0 && build < it.min_build {
        return None; // Windows 11-only value on Windows 10: never counts against the tweak
    }
    if it.covered_by.is_some() {
        return None; // Windows may lock this value; the matching policy is checked as its own item
    }
    if it.level == Level::Hard && !hard {
        return None; // 'policy only' mode: the hard layer is not expected
    }
    if !it.cat.has_state() {
        return None;
    }
    Some(matches(cur, it.val))
}

/// Result of the read-only check for one tweak (shown as a tag on its card).
#[derive(Clone, Debug)]
pub struct CatCheck {
    pub state: CatState,
    /// Short plain summary, e.g. "41 of 44 settings in place".
    pub summary: String,
    pub fails: Vec<String>,
    pub unknowns: Vec<String>,
}

impl CatCheck {
    pub fn from_tally(t: &Tally) -> Self {
        let total = t.pass + t.weak + t.fail + t.unknown;
        let summary = match t.state() {
            CatState::Applied => format!("All {total} checked settings are in place."),
            _ => {
                let mut s = format!("{} of {total} checked settings are in place", t.pass + t.weak);
                if t.unknown > 0 {
                    s.push_str(&format!(", {} could not be read", t.unknown));
                }
                s.push('.');
                s
            }
        };
        CatCheck { state: t.state(), summary, fails: t.fails.clone(), unknowns: t.unknowns.clone() }
    }
}

fn short_reg(it: &RegItem) -> String {
    let leaf = it.path.rsplit('\\').next().unwrap_or(it.path);
    format!("{leaf}\\{}", it.name)
}

/// The same read-only checks as Verify, tallied per tweak, without writing anything: no log file, no state.json,
/// no registry or service changes. Everything that needs Administrator rights is reported as unknown (not as
/// missing) when the app is not elevated or the query fails. Cleanup and OneDrive are not checked.
pub fn check_states(admin: bool, ctx: ViewCtx) -> Vec<(Cat, CatCheck)> {
    let build = sys::os_build();
    let mode = mode_policy_only();
    let hard = mode != Some(true);
    let temp = temp_allow_state();
    let mut tallies: Vec<(Cat, Tally)> = Cat::ALL.iter().copied().filter(|c| c.has_state() && c.is_visible(ctx)).map(|c| (c, Tally::default())).collect();
    fn t(v: &mut [(Cat, Tally)], c: Cat) -> &mut Tally {
        &mut v.iter_mut().find(|(k, _)| *k == c).expect("stateful category").1
    }
    const NEEDS_ADMIN: &str = "needs Administrator rights to read";

    if temp.is_some() && Cat::Updates.is_visible(ctx) {
        t(&mut tallies, Cat::Updates).fail("updates are temporarily allowed (use Restore update kill)");
    }
    for it in REG {
        if !it.cat.is_visible(ctx) {
            continue;
        }
        let cur = sys::reg_get(it.path, it.name);
        match reg_check(it, &cur, build, hard) {
            Some(true) => t(&mut tallies, it.cat).pass(),
            Some(false) => t(&mut tallies, it.cat).fail(short_reg(it)),
            None => {}
        }
    }
    if Cat::PinWin11.is_visible(ctx) {
        if pin_info_matches() {
            t(&mut tallies, Cat::PinWin11).pass();
        } else {
            t(&mut tallies, Cat::PinWin11).fail("WindowsUpdate\\TargetReleaseVersionInfo");
        }
    }
    if Cat::ClassicMenu.is_visible(ctx) {
        if classic_menu_ok() {
            t(&mut tallies, Cat::ClassicMenu).pass();
        } else {
            t(&mut tallies, Cat::ClassicMenu).fail("classic context menu keys");
        }
    }
    if Cat::ZipFolders.is_visible(ctx) {
        if zip_folders_ok() {
            t(&mut tallies, Cat::ZipFolders).pass();
        } else {
            t(&mut tallies, Cat::ZipFolders).fail("per-user zip-folder override");
        }
    }
    if Cat::AcroTray.is_visible(ctx) {
        let a = t(&mut tallies, Cat::AcroTray);
        if acro_block_in_place() {
            a.pass();
        } else {
            a.fail("AcroTray.exe launch block is not in place");
        }
        if acro_run_entries().is_empty() {
            a.pass();
        } else {
            a.fail("a Run entry starts AcroTray.exe");
        }
        if !acro_startup_links().is_empty() {
            a.fail("a Startup-folder shortcut starts AcroTray.exe");
        }
        if sys::process_stats(ACRO_EXE).0 == 0 {
            a.weak();
        } else {
            a.fail("AcroTray.exe is running");
        }
    }
    if Cat::AiHost.is_visible(ctx) {
        match sys::svc_config(sys::AI_HOST_SERVICE) {
            Ok(c) if c.start == 3 || c.start == 4 => t(&mut tallies, Cat::AiHost).pass(),
            _ => t(&mut tallies, Cat::AiHost).fail("WSAIFabricSvc start type is not Manual"),
        }
    }
    if Cat::BlackTaskbar.is_visible(ctx) {
        if black_taskbar_palette_ok() {
            t(&mut tallies, Cat::BlackTaskbar).pass();
        } else {
            t(&mut tallies, Cat::BlackTaskbar).fail("Explorer\\Accent\\AccentPalette");
        }
    }
    if Cat::Updates.is_visible(ctx) {
        let u = t(&mut tallies, Cat::Updates);
        for (s, _, _) in SERVICES {
            match svc_start(s) {
                None if *s == "uhssvc" => u.weak(),
                None => {}
                Some(4) => u.pass(),
                Some(_) if !hard => {}
                Some(_) => {
                    let reset = load_state().contains_key(&format!("SVC|{s}"));
                    if reset {
                        u.fail(format!("service {s} is not disabled (Windows reset this after Apply)"));
                    } else {
                        u.fail(format!("service {s} is not disabled"));
                    }
                }
            }
        }
        if hard {
            for name in LOCK_SERVICES {
                match sys::key_sddl(&svc_key(name)) {
                    Ok(sd) if lock_in_place(&sd) => u.pass(),
                    Ok(_) => u.fail(format!("{name} service key is not locked")),
                    Err(_) if svc_start(name).is_none() => {}
                    Err(_) => u.unknown(format!("{name} service key lock could not be read")),
                }
            }
            let active: Vec<&&str> = FW_SERVICES.iter().filter(|s| svc_start(s).is_some()).collect();
            if !active.is_empty() {
                if !admin {
                    u.unknown(format!("firewall rules {NEEDS_ADMIN}"));
                } else {
                    match fw_inventory() {
                        FwQuery::Unavailable(e) => u.unknown(format!("firewall rules could not be read ({})", e.lines().next().unwrap_or("access denied"))),
                        FwQuery::Ok(out) => {
                            for s in active {
                                let n = format!("{FW_PREFIX}{s}");
                                if fw_rule_present(&out, &n) {
                                    u.pass();
                                } else if temp.is_some() {
                                    // Lifted on purpose; Verify already WARNs. Do not count as missing.
                                } else {
                                    u.fail(format!("firewall rule {n}"));
                                }
                            }
                        }
                    }
                }
            }
        }
        // NotificationLevel is not written by Apply; it is informational only and does not count toward the card tag.
    }

    if Cat::Copilot.is_visible(ctx) {
        let c = t(&mut tallies, Cat::Copilot);
        if !admin {
            c.unknown(format!("installed apps {NEEDS_ADMIN}"));
        } else {
            let (ok, out) = sys::ps("Get-AppxPackage -AllUsers -Name '*Copilot*' | ForEach-Object { $_.PackageFullName }");
            if !ok {
                c.unknown("installed Copilot apps could not be read");
            } else if out.lines().any(|l| !l.trim().is_empty()) {
                c.fail("a Copilot app is still installed");
            } else {
                c.weak();
            }
            let (ok, out) = sys::ps("Get-AppxProvisionedPackage -Online | Where-Object { $_.DisplayName -like '*Copilot*' } | ForEach-Object { $_.PackageName }");
            if !ok {
                c.unknown("provisioned Copilot package could not be read");
            } else if out.trim().is_empty() {
                c.weak();
            } else {
                c.fail("a provisioned Copilot package is still present");
            }
        }
        // PKG_M365 (OfficeHub) is only a WARN in Verify (kept on purpose with 'keep Microsoft 365'), so it is not counted.
        if sys::key_exists(&format!(r"{DEPROV_ROOT}\{}", PKG_COPILOT.1)) {
            c.pass();
        } else {
            c.fail("Copilot is not marked as removed (Deprovisioned key)");
        }
        let (ok, out) = sys::run("tasklist.exe", &["/FO", "CSV", "/NH"]);
        if ok {
            let low = out.to_ascii_lowercase();
            if COPILOT_PROCS.iter().any(|p| low.contains(&format!("\"{}\"", p.to_ascii_lowercase()))) {
                c.fail("a Copilot process is running");
            } else {
                c.weak();
            }
        } else {
            c.unknown("running processes could not be read");
        }
    }
    if Cat::GodMode.is_visible(ctx) {
        let g = t(&mut tallies, Cat::GodMode);
        if existing_godmode_folders().is_empty() {
            g.fail("God Mode folder is not on the Desktop or Public Desktop")
        } else {
            g.pass()
        }
    }
    tallies.into_iter().map(|(c, tl)| (c, CatCheck::from_tally(&tl))).collect()
}

// ---------------- revert ----------------
pub(crate) fn num(v: &Value) -> Option<u32> {
    // PowerShell records a DWord above 0x7FFFFFFF as a negative number (same 32 bits); accept both.
    v.as_u64().map(|x| x as u32).or_else(|| v.as_i64().map(|x| x as u32)).or_else(|| v.as_str().and_then(|s| s.parse().ok()))
}

fn revert_service(log: &mut Log, s: &str, def: u32, ddef: Option<u32>) {
    let id = format!("SVC|{s}");
    let st = load_state();
    let (start, delayed) = match st.get(&id) {
        Some(e) => (num(&e["Start"]).unwrap_or(def), num(&e["DelayedAutostart"])),
        None => {
            if svc_start(s) == Some(4) {
                log.w(Lvl::Warn, format!("No recorded original for {s}; using stock default Start={def}"));
                (def, ddef)
            } else {
                log.w(Lvl::Skip, format!("Service {s} not disabled by this app; left alone"));
                return;
            }
        }
    };
    set_service(log, s, start, delayed, false, false);
    if svc_start(s) == Some(start) {
        forget(&id);
    }
}

pub(crate) fn revert_reg_item(log: &mut Log, it: &RegItem) {
    let id = format!("REG|{}|{}", it.path, it.name);
    let target = format!("{}\\{}", it.path, it.name);
    let cur = sys::reg_get(it.path, it.name);
    let st = load_state();
    match st.get(&id) {
        Some(e) if e["Existed"].as_bool() == Some(true) => {
            let r = match e["ValueKind"].as_str() {
                Some("DWord") => num(&e["Value"]).ok_or("bad value".to_string()).and_then(|v| sys::reg_set_dword(it.path, it.name, v)),
                Some("String") => sys::reg_set_string(it.path, it.name, e["Value"].as_str().unwrap_or("")),
                k => Err(format!("original type {k:?} not restorable by the app")),
            };
            match r {
                Ok(()) => {
                    log.w(Lvl::Set, format!("{target} : {} -> {} [original restored]", cur.show(), e["Value"]));
                    forget(&id);
                }
                Err(x) => log.w(Lvl::Warn, format!("{target} : {x}")),
            }
        }
        Some(_) => {
            if cur != Cur::Absent {
                match sys::reg_delete_value(it.path, it.name) {
                    Ok(()) => log.w(Lvl::Set, format!("{target} : {} -> <absent> [was not set before]", cur.show())),
                    Err(x) => log.error(it.cat, &target, "couldn't restore", &x),
                }
            }
            forget(&id);
        }
        None => {
            if matches(&cur, it.val) {
                match sys::reg_delete_value(it.path, it.name) {
                    Ok(()) => log.w(Lvl::Set, format!("{target} : {} -> <absent> [no recorded original; Windows default applies]", cur.show())),
                    Err(x) => log.error(it.cat, &target, "couldn't restore", &x),
                }
            } else {
                log.w(Lvl::Skip, format!("{target} not set by this kit (now {}) - left alone", cur.show()));
            }
        }
    }
}

pub fn revert(log: &mut Log, cats: &[Cat]) {
    log.w(Lvl::Info, format!("Reverting: {}", cats.iter().map(|c| c.id()).collect::<Vec<_>>().join(", ")));
    if cats.contains(&Cat::Updates) {
        // Stop the timed restore first so it can't re-kill mid-revert.
        clear_temp_allow(log);
        firewall_remove(log);
        restore_service_sids(log);
        for (s, def, ddef) in SERVICES {
            revert_service(log, s, *def, *ddef);
        }
        // After Start is back (we still hold the key), hand owner + permissions back.
        restore_acls(log);
        let st = load_state();
        // OneDrive tasks belong to the OneDrive wizard's own Undo, not to Revert > Updates.
        for (id, e) in st.iter().filter(|(k, e)| k.starts_with("TASK|") && e["Category"].as_str() != Some("OneDrive")) {
            let (p, n, s) = (e["TaskPath"].as_str().unwrap_or(""), e["TaskName"].as_str().unwrap_or(""), e["State"].as_str().unwrap_or("Ready"));
            if s == "Disabled" {
                forget(id);
                continue;
            }
            if enable_task(log, p, n, s) {
                forget(id);
            }
        }
        forget("MODE|Updates");
    }
    for it in REG.iter().filter(|i| cats.contains(&i.cat) && i.cat != Cat::ChromeAI && i.cat != Cat::EdgePdf) {
        revert_reg_item(log, it);
    }
    if cats.contains(&Cat::Copilot) {
        for (_, fam) in [PKG_COPILOT, PKG_M365] {
            let k = format!(r"{DEPROV_ROOT}\{fam}");
            if sys::key_exists(&k) {
                match sys::reg_delete_key(&k) {
                    Ok(()) => log.w(Lvl::Set, format!("{k} : present -> deleted")),
                    Err(e) => log.error(Cat::Copilot, &k, "couldn't delete the block-reinstall key", &e),
                }
            }
            forget(&format!("KEY|{k}"));
        }
        log.w(Lvl::Info, "Removed apps are not reinstalled. Get Copilot / Microsoft 365 Copilot from the Microsoft Store if wanted (needs Windows Update service enabled).");
    }
    if cats.contains(&Cat::GodMode) {
        revert_godmode(log);
    }
    if cats.contains(&Cat::ClassicMenu) {
        revert_classic_menu(log);
    }
    if cats.contains(&Cat::ZipFolders) {
        revert_zip_folders(log);
    }
    if cats.contains(&Cat::BlackTaskbar) {
        revert_black_taskbar(log);
    }
    if cats.contains(&Cat::AiHost) {
        revert_ai_host(log);
    }
    if cats.contains(&Cat::UnifiedMemory) {
        unified_memory_report(log, ViewCtx { build: sys::os_build(), expert: true, home: sys::is_home_edition(), recall: sys::recall_present(), ai_host: sys::ai_host_present(), unified_memory: sys::unified_memory_present(), chrome: sys::chrome_installed(), acrobat: sys::acrobat_installed() || acro_recorded() });
    }
    if cats.contains(&Cat::ChromeAI) {
        revert_chrome_ai(log);
    }
    if cats.contains(&Cat::AcroTray) {
        revert_acrotray(log);
    }
    if cats.contains(&Cat::EdgePdf) {
        revert_edge_pdf(log);
    }
    if cats.contains(&Cat::PinWin11) {
        // TargetReleaseVersionInfo is not in REG; revert the recorded value.
        let it = RegItem { cat: Cat::PinWin11, path: WU_POL, name: PIN_INFO, val: Val::S(""), level: Level::Core, min_build: 0, covered_by: None };
        revert_reg_item(log, &it);
        forget(PIN_STATE);
    }
    let e = log.errors;
    if e == 0 {
        log.w(Lvl::Info, "Revert finished. Reboot. Revert cannot recreate an unknown earlier state perfectly.");
    } else {
        log.w(Lvl::Warn, format!("Revert finished with {}. Reboot. Revert cannot recreate an unknown earlier state perfectly.", problem::problems_phrase(e)));
    }
    log.emit_summary("Revert finished");
    log.done("Revert finished");
}

#[cfg(test)]
mod check_tests {
    use super::*;

    fn item(cat: Cat, level: Level, min_build: u32) -> RegItem {
        RegItem { cat, path: r"HKLM:\SOFTWARE\Test", name: "V", val: Val::D(1), level, min_build, covered_by: None }
    }

    #[test]
    fn matching_value_passes_and_other_values_fail() {
        let it = item(Cat::Spotlight, Level::Core, 0);
        assert_eq!(reg_check(&it, &Cur::D(1), 19045, true), Some(true));
        assert_eq!(reg_check(&it, &Cur::D(0), 19045, true), Some(false));
        assert_eq!(reg_check(&it, &Cur::Absent, 19045, true), Some(false));
        assert_eq!(reg_check(&it, &Cur::S("1".into()), 19045, true), Some(false));
    }

    #[test]
    fn windows_11_only_values_are_not_checked_on_windows_10() {
        let it = item(Cat::Spotlight, Level::BestEffort, WIN11_BUILD);
        // Absent on Windows 10 must NOT count against the tweak (so it cannot cause "Partly applied").
        assert_eq!(reg_check(&it, &Cur::Absent, 19045, true), None);
        assert_eq!(reg_check(&it, &Cur::Absent, 22631, true), Some(false));
        assert_eq!(reg_check(&it, &Cur::D(1), 22631, true), Some(true));
    }

    #[test]
    fn hard_layer_is_skipped_in_policy_only_mode() {
        let it = item(Cat::Updates, Level::Hard, 0);
        assert_eq!(reg_check(&it, &Cur::Absent, 19045, false), None);
        assert_eq!(reg_check(&it, &Cur::Absent, 19045, true), Some(false));
    }

    #[test]
    fn covered_values_and_actions_are_not_checked() {
        let mut it = item(Cat::Spotlight, Level::BestEffort, 0);
        it.covered_by = Some((r"HKLM:\SOFTWARE\Test", "P"));
        assert_eq!(reg_check(&it, &Cur::Absent, 19045, true), None);
        let od = item(Cat::OneDrive, Level::Core, 0);
        assert_eq!(reg_check(&od, &Cur::Absent, 19045, true), None);
    }

    #[test]
    fn win11_only_catalog_values_never_fail_on_windows_10() {
        // A PC where every Windows 10 value is in place must come out Applied even though Win11-only values are absent.
        let mut t = Tally::default();
        for it in REG.iter().filter(|i| i.cat == Cat::Spotlight) {
            let cur = if it.min_build > 0 { Cur::Absent } else { match it.val { Val::D(v) => Cur::D(v), Val::S(s) => Cur::S(s.into()) } };
            match reg_check(it, &cur, 19045, true) {
                Some(true) => t.pass(),
                Some(false) => t.fail("x"),
                None => {}
            }
        }
        assert!(REG.iter().any(|i| i.cat == Cat::Spotlight && i.min_build > 0));
        assert_eq!(t.state(), CatState::Applied);
    }

    #[test]
    fn recorded_dword_accepts_both_signed_and_unsigned_forms() {
        // The app records 0xFF000000 as 4278190080; the PowerShell kit records the same 32 bits as -16777216.
        assert_eq!(num(&json!(4278190080u64)), Some(0xFF00_0000));
        assert_eq!(num(&json!(-16777216i64)), Some(0xFF00_0000));
        assert_eq!(num(&json!("200")), Some(200));
        assert_eq!(hex_decode(&hex_encode(&[0x00, 0xab, 0xff])), Some(vec![0x00, 0xab, 0xff]));
        assert_eq!(hex_decode("abc"), None);
    }

    #[test]
    fn check_is_read_only_and_covers_only_stateful_tweaks() {
        let state = state_path();
        let log_dir = root_dir().join("Logs");
        let before = (state.exists(), std::fs::read_dir(&log_dir).map(|d| d.count()).unwrap_or(0));
        let ctx = ViewCtx { build: sys::os_build(), expert: true, home: sys::is_home_edition(), recall: true, ai_host: true, unified_memory: true, chrome: true, acrobat: true };
        let res = check_states(false, ctx);
        let after = (state.exists(), std::fs::read_dir(&log_dir).map(|d| d.count()).unwrap_or(0));
        assert_eq!(before, after, "the check must not create state.json or log files");
        let cats: Vec<Cat> = res.iter().map(|(c, _)| *c).collect();
        assert!(!cats.contains(&Cat::Cleanup) && !cats.contains(&Cat::OneDrive));
        for c in Cat::ALL {
            if c.has_state() && c.is_visible(ctx) {
                assert!(cats.contains(&c), "{c:?} missing");
            } else {
                assert!(!cats.contains(&c), "{c:?} should be skipped");
            }
        }
        // Not elevated: Copilot's app list cannot be read, so it can never claim Applied.
        let copilot = res.iter().find(|(c, _)| *c == Cat::Copilot).unwrap();
        assert_ne!(copilot.1.state, CatState::Applied);
        assert!(!copilot.1.unknowns.is_empty());
    }
}
