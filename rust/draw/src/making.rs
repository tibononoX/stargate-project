//! A program being made: by a thread of the pool; in a page by the browser, several side by side (docs/systems/the-page.md).
use std::sync::{Arc, OnceLock};

use base::jobs::{Need, Pool, State};
use web_time::Instant;

use crate::programs::{Made, Order};

/// The program, and how long it took to make, ns; or what was wrong.
pub(crate) type Came = Result<(Made, u64), String>;

#[cfg(not(target_arch = "wasm32"))]
pub(crate) struct Making(base::jobs::Asked<Came>);
#[cfg(not(target_arch = "wasm32"))]
impl Making {
    /// `begun`: told when a thread begins it.
    pub fn of(order: Order, pool: &Pool, need: Need, begun: Arc<OnceLock<Instant>>) -> Making {
        Making(pool.ask(need, move |_| {
            begun.get_or_init(Instant::now);
            order.made()
        }))
    }
    pub fn take(&mut self) -> State<Came> {
        self.0.take()
    }
}

#[cfg(target_arch = "wasm32")]
mod apart {
    use wasm_bindgen::prelude::*;
    #[wasm_bindgen(module = "/src/apart.js")]
    extern "C" {
        pub fn heard(device: &JsValue, jobs: usize);
        pub fn one() -> JsValue;
        pub fn during(o: &JsValue);
        pub fn came(o: &JsValue) -> bool;
        pub fn wrong(o: &JsValue) -> String;
    }
}
#[cfg(target_arch = "wasm32")]
pub(crate) struct Making {
    order: Order,
    one: wasm_bindgen::JsValue,
    from: Instant,
}
#[cfg(target_arch = "wasm32")]
impl Making {
    /// So many at a time as leave the computer room, the pool's threads at work beside them (`apart.js`).
    pub fn of(order: Order, pool: &Pool, _: Need, begun: Arc<OnceLock<Instant>>) -> Making {
        if let Some(d) = order.device().as_webgpu() {
            apart::heard(d, pool.threads());
        }
        let m = Making { order, one: apart::one(), from: *begun.get_or_init(Instant::now) };
        // (What is wrong with it is told by the browser, once it has read it.)
        let _ = m.made();
        m
    }
    fn made(&self) -> Came {
        apart::during(&self.one);
        let made = self.order.made();
        apart::during(&wasm_bindgen::JsValue::NULL);
        made
    }
    pub fn take(&mut self) -> State<Came> {
        let wrong = apart::wrong(&self.one);
        if !wrong.is_empty() {
            return State::Done(Err(wrong));
        }
        if !apart::came(&self.one) {
            return State::Waiting;
        }
        State::Done(self.made().map(|(m, _)| (m, self.from.elapsed().as_nanos() as u64)))
    }
}
