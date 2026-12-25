//! `ascended [told]`: the Ascended Editor's window (docs/ASCENDED_EDITOR_PLAN.md). Its options are the game's own where they are the same
//! (`desk::told`), read by the game's own reader.
use std::path::PathBuf;
use std::sync::Arc;

use ascended::host::{Opened, Program};
use base::jobs::Pool;
use desk::reports::Reports;
use winit::event_loop::{ControlFlow, EventLoop};

fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    if let Some(all) = desk::driven::reads(std::env::args()) {
        std::process::exit(i32::from(!all));
    }
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!("{}\n\nOrders (--drive), {}", ascended::HELP, desk::driven::HELP);
        return Ok(());
    }
    if let Some(to) = args.iter().find_map(|a| a.strip_prefix("--hear=")) {
        let words: Vec<String> = args.iter().filter(|a| !a.starts_with("--hear=")).cloned().collect();
        println!("{}", ascended::sounds::file::alone(&desk::files::root()?, &PathBuf::from(to), &words)?);
        return Ok(());
    }
    let shot = args.iter().find_map(|a| a.strip_prefix("--shot=")).map(PathBuf::from);
    args.retain(|a| !a.starts_with("--shot="));
    let open = args.iter().find_map(|a| a.strip_prefix("--open=")).map(|w| desk::told::which(w).ok_or(format!("--open={w}?\n{}", ascended::HELP))).transpose()?;
    args.retain(|a| !a.starts_with("--open="));
    // (`--size`, the game's picture's: here the window's, pixels; the UI the same size in it whatever it is.)
    let size = args
        .iter()
        .find_map(|a| a.strip_prefix("--size="))
        .map(|s| s.split_once('x').and_then(|(w, h)| Some([w.parse().ok()?, h.parse().ok()?])).ok_or(format!("--size={s}?")))
        .transpose()?;
    args.retain(|a| !a.starts_with("--size="));
    let state = args.iter().find_map(|a| a.strip_prefix("--state=")).map(PathBuf::from);
    args.retain(|a| !a.starts_with("--state="));
    // (Driven, where the game was last is not read: `Told::of`.)
    let resumes = args.iter().any(|a| a.starts_with("--resume")) && !args.iter().any(|a| a.starts_with("--drive"));
    if !args.iter().any(|a| a.starts_with("--world=")) && !resumes {
        args.push("--world=3000".into());
    }
    let root = desk::files::root()?;
    let mut told = desk::told::Told::of(args.into_iter())?;
    desk::resume::started(&mut told, &root);
    // (Never the game's keeper of where it is: the editor reads it, never writes it.)
    told.resume = None;
    let reports = Reports::start(&told.logs.as_ref().map_or_else(|| root.join("logs").join("ascended"), PathBuf::from), &told);
    let events = EventLoop::with_user_event().build().map_err(|e| e.to_string())?;
    events.set_control_flow(ControlFlow::Poll);
    let proxy = events.create_proxy();
    let state = state.unwrap_or_else(|| ascended::state::file(&root));
    let pool = Arc::new(Pool::for_this_computer());
    let mut program = Program::new(Opened { told, root, state, pool: pool.clone(), reports: reports.clone(), shot, open, size, proxy });
    let ran = events.run_app(&mut program).map_err(|e| e.to_string());
    // (The jobs in hand are not waited for, as letting the pool go does: a shader may be 20 s from its end, and the window stood there all that time,
    // answering nothing. They end with the program; what they write is there whole or not at all. The editor's state is written as it shuts.)
    std::mem::forget(pool);
    ran?;
    match program.failed {
        Some(e) => {
            reports.failed(&e);
            Err(e)
        }
        None => {
            reports.ended();
            Ok(())
        }
    }
}
