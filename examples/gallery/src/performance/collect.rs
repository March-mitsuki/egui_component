//! Times the scopes that egui, its backend and `egui_component` mark with `profiling`,
//! which reach us as `tracing` spans.
use std::{cell::RefCell, collections::HashMap, fmt};

use tracing::{
    Metadata, Subscriber,
    callsite::Identifier,
    field::{Field, Visit},
    span::{Attributes, Id},
};
use tracing_subscriber::{Layer, filter::filter_fn, layer::Context, registry::LookupSpan};
use web_time::Instant;

/// The scope that turns a canvas of `egui_component::vector` into pixels. Its tag is the
/// size, such as `200x100`.
const RASTERIZE: &str = "egui_component::vector::render::rasterize";

/// What one scope took in some time.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Cost {
    /// Seconds from its start to its end.
    pub total: f64,
    /// The same without the scopes inside it.
    pub own: f64,
    pub calls: u32,
}

impl std::ops::AddAssign for Cost {
    fn add_assign(&mut self, other: Self) {
        self.total += other.total;
        self.own += other.own;
        self.calls += other.calls;
    }
}

/// What was collected since the last [`take`].
#[derive(Clone, Debug, Default)]
pub struct Collected {
    pub scopes: HashMap<&'static str, Cost>,
    /// How many scopes were timed, to tell what timing them cost.
    pub timed: u32,
    /// Pixels that canvases drew anew.
    pub pixels: u64,
}

struct Open {
    scope: usize,
    start: f64,
    /// Seconds in the scopes inside it.
    inside: f64,
}

struct Scope {
    /// Kept for good: there are only as many as there are marks in the source.
    name: &'static str,
    cost: Cost,
    /// How many of it are open, as one can be inside another.
    open: u32,
}

#[derive(Default)]
struct Collector {
    by_mark: HashMap<Identifier, usize>,
    scopes: Vec<Scope>,
    open: Vec<Open>,
    timed: u32,
    pixels: u64,
}

impl Collector {
    fn scope(&mut self, mark: Identifier, name: impl FnOnce() -> String) -> usize {
        *self.by_mark.entry(mark).or_insert_with(|| {
            self.scopes.push(Scope {
                name: name().leak(),
                cost: Cost::default(),
                open: 0,
            });
            self.scopes.len() - 1
        })
    }

    fn enter(&mut self, scope: usize, now: f64) {
        self.scopes[scope].open += 1;
        self.open.push(Open {
            scope,
            start: now,
            inside: 0.0,
        });
    }

    fn exit(&mut self, scope: usize, now: f64) {
        // Guards are dropped from the inside out, so it is the last one.
        if self.open.last().is_none_or(|open| open.scope != scope) {
            return;
        }
        self.credit(self.open.len() - 1, now);
        self.open.pop();
        let scope = &mut self.scopes[scope];
        scope.open -= 1;
        scope.cost.calls += 1;
        self.timed += 1;
    }

    /// Adds what the open scope `index` took until `now`.
    fn credit(&mut self, index: usize, now: f64) {
        let Open {
            scope,
            start,
            inside,
        } = self.open[index];
        let took = (now - start).max(0.0);
        let scope_open = self.open[..index].iter().any(|open| open.scope == scope);
        let cost = &mut self.scopes[scope].cost;
        cost.own += (took - inside).max(0.0);
        // The one around it has this time already.
        if !scope_open {
            cost.total += took;
        }
        if let Some(around) = index.checked_sub(1) {
            self.open[around].inside += took;
        }
    }

    fn take(&mut self, now: f64) -> Collected {
        // A frame starts inside scopes of the backend. They are split here, so a frame has
        // only its own time.
        for index in (0..self.open.len()).rev() {
            self.credit(index, now);
        }
        for open in &mut self.open {
            open.start = now;
            open.inside = 0.0;
        }
        let mut scopes = HashMap::new();
        for scope in &mut self.scopes {
            let cost = std::mem::take(&mut scope.cost);
            if cost != Cost::default() {
                // One function can have several marks of one name.
                *scopes.entry(scope.name).or_insert_with(Cost::default) += cost;
            }
        }
        Collected {
            scopes,
            timed: std::mem::take(&mut self.timed),
            pixels: std::mem::take(&mut self.pixels),
        }
    }
}

thread_local! {
    /// Only the thread that draws is measured: others fill a collector no one reads.
    static COLLECTOR: RefCell<Collector> = RefCell::default();
    static START: Instant = Instant::now();
}

/// Seconds on a clock of this thread.
pub fn now() -> f64 {
    START.with(|start| start.elapsed().as_secs_f64())
}

/// What this thread collected since the last call.
pub fn take() -> Collected {
    COLLECTOR.with_borrow_mut(|collector| collector.take(now()))
}

/// Seconds that timing one scope takes, measured on many.
pub fn cost_of_timing() -> f64 {
    const SCOPES: u32 = 5000;
    take();
    let start = now();
    for _ in 0..SCOPES {
        let _span = tracing::info_span!(target: "egui_component::timing", "timing").entered();
    }
    let took = now() - start;
    take();
    took / f64::from(SCOPES)
}

/// Whether a span is a mark of egui, its backend or this library.
fn measured(metadata: &Metadata<'_>) -> bool {
    let target = metadata.target();
    metadata.is_span()
        && ["egui", "epaint", "eframe"]
            .iter()
            .any(|name| target.starts_with(name))
}

struct Timer;

/// The layer that fills the collector.
pub fn layer<S>() -> impl Layer<S>
where
    S: Subscriber + for<'a> LookupSpan<'a>,
{
    Timer.with_filter(filter_fn(measured))
}

impl<S: Subscriber + for<'a> LookupSpan<'a>> Layer<S> for Timer {
    fn on_new_span(&self, attributes: &Attributes<'_>, _id: &Id, _ctx: Context<'_, S>) {
        let metadata = attributes.metadata();
        COLLECTOR.with_borrow_mut(|collector| {
            let scope = collector.scope(metadata.callsite(), || {
                let mut fields = Fields::default();
                attributes.record(&mut fields);
                match fields.message {
                    // `function_scope!` gives the function's path as the message.
                    Some(function) => function_name(&function),
                    None => format!("{}: {}", metadata.target(), metadata.name()),
                }
            });
            if collector.scopes[scope].name == RASTERIZE {
                let mut fields = Fields::default();
                attributes.record(&mut fields);
                collector.pixels += fields.tag.as_deref().map_or(0, pixels);
            }
        });
    }

    fn on_enter(&self, id: &Id, ctx: Context<'_, S>) {
        if let Some(metadata) = ctx.metadata(id) {
            COLLECTOR.with_borrow_mut(|collector| {
                let scope = collector.by_mark.get(&metadata.callsite()).copied();
                if let Some(scope) = scope {
                    collector.enter(scope, now());
                }
            });
        }
    }

    fn on_exit(&self, id: &Id, ctx: Context<'_, S>) {
        if let Some(metadata) = ctx.metadata(id) {
            COLLECTOR.with_borrow_mut(|collector| {
                let scope = collector.by_mark.get(&metadata.callsite()).copied();
                if let Some(scope) = scope {
                    collector.exit(scope, now());
                }
            });
        }
    }
}

#[derive(Default)]
struct Fields {
    message: Option<String>,
    tag: Option<String>,
}

impl Visit for Fields {
    fn record_str(&mut self, field: &Field, value: &str) {
        self.record_debug(field, &format_args!("{value}"));
    }

    fn record_debug(&mut self, field: &Field, value: &dyn fmt::Debug) {
        match field.name() {
            "message" => self.message = Some(format!("{value:?}")),
            "tag" => self.tag = Some(format!("{value:?}")),
            _ => {}
        }
    }
}

/// A function's path without its type arguments and closures.
fn function_name(path: &str) -> String {
    let path = path.replace("::{{closure}}", "");
    // `<Type as Trait>::function` is the type's function.
    let of_trait = path.strip_prefix('<').and_then(|path| {
        let (this, rest) = path.split_once(" as ")?;
        Some(format!("{this}{}", &rest[rest.rfind(">::")? + 1..]))
    });
    let path = of_trait.unwrap_or(path);
    let (mut name, mut depth) = (String::new(), 0);
    for c in path.chars() {
        match c {
            '<' => depth += 1,
            '>' if depth > 0 => depth -= 1,
            c if depth == 0 => name.push(c),
            _ => {}
        }
    }
    let name = name.replace("::::", "::");
    name.trim_matches(':').to_owned()
}

/// The pixels in a size such as `200x100`.
fn pixels(size: &str) -> u64 {
    size.split_once('x')
        .and_then(|(w, h)| Some(w.parse::<u64>().ok()? * h.parse::<u64>().ok()?))
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64) {
        assert!((a - b).abs() < 1e-9, "{a}, not {b}");
    }

    fn collector() -> (Collector, usize, usize) {
        let mut collector = Collector::default();
        for name in ["outer", "inner"] {
            collector.scopes.push(Scope {
                name,
                cost: Cost::default(),
                open: 0,
            });
        }
        (collector, 0, 1)
    }

    #[test]
    fn a_scope_has_its_time_with_and_without_what_is_inside() {
        let (mut c, outer, inner) = collector();
        c.enter(outer, 1.0);
        for start in [2.0, 4.0] {
            c.enter(inner, start);
            c.exit(inner, start + 1.0);
        }
        c.exit(outer, 7.0);
        let taken = c.take(8.0);
        let (outer, inner) = (taken.scopes["outer"], taken.scopes["inner"]);
        close(outer.total, 6.0);
        close(outer.own, 4.0);
        close(inner.total, 2.0);
        close(inner.own, 2.0);
        assert_eq!((outer.calls, inner.calls, taken.timed), (1, 2, 3));
        assert!(c.take(9.0).scopes.is_empty(), "each time is given once");
    }

    #[test]
    fn a_scope_inside_itself_counts_once() {
        let (mut c, outer, _) = collector();
        c.enter(outer, 0.0);
        c.enter(outer, 1.0);
        c.exit(outer, 3.0);
        c.exit(outer, 4.0);
        let cost = c.take(4.0).scopes["outer"];
        close(cost.total, 4.0);
        close(cost.own, 4.0);
        assert_eq!(cost.calls, 2);
    }

    #[test]
    fn a_scope_open_between_frames_is_split() {
        let (mut c, outer, inner) = collector();
        c.enter(outer, 0.0);
        c.enter(inner, 1.0);
        let first = c.take(3.0);
        close(first.scopes["outer"].total, 3.0);
        close(first.scopes["outer"].own, 1.0);
        close(first.scopes["inner"].total, 2.0);
        c.exit(inner, 4.0);
        c.exit(outer, 6.0);
        let second = c.take(6.0);
        close(second.scopes["outer"].total, 3.0);
        close(second.scopes["outer"].own, 2.0);
        close(second.scopes["inner"].total, 1.0);
    }

    #[test]
    fn marks_become_readable_names() {
        for (path, name) in [
            (
                "egui::context::Context::tessellate",
                "egui::context::Context::tessellate",
            ),
            (
                "egui::context::Context::run::{{closure}}",
                "egui::context::Context::run",
            ),
            (
                "a::List<'_, T>::show<alloc::vec::Vec<u8>, K>",
                "a::List::show",
            ),
            ("a::b::<impl a::C>::d", "a::b::d"),
            ("<a::B as c::D>::e", "a::B::e"),
            ("<a::B<_> as c::D<e::F>>::g", "a::B::g"),
        ] {
            assert_eq!(function_name(path), name);
        }
        assert_eq!(pixels("200x100"), 20_000);
        assert_eq!(pixels("?"), 0);
    }

    #[test]
    fn a_canvas_reaches_the_collector_through_tracing() {
        use eframe::egui::{self, Color32, Pos2, Rect, vec2};
        use egui_component::vector::{Path, VectorCanvas};
        use tracing_subscriber::layer::SubscriberExt as _;

        let subscriber = tracing_subscriber::registry().with(layer());
        tracing::subscriber::with_default(subscriber, || {
            take();
            let ctx = egui::Context::default();
            let mut output = ctx.run_ui(Default::default(), |ui| {
                let area = Rect::from_min_size(Pos2::ZERO, vec2(40.0, 30.0));
                for _ in 0..2 {
                    VectorCanvas::new(area)
                        .show(ui, |p| p.fill(&Path::rect(area, 4.0), Color32::RED));
                }
            });
            output.textures_delta.clear();
            let taken = take();
            assert_eq!(taken.pixels, 2 * 40 * 30);
            assert_eq!(taken.scopes[RASTERIZE].calls, 2);
            let canvas = taken.scopes["egui_component::vector::canvas::VectorCanvas::show"];
            assert!(canvas.calls == 2 && canvas.total >= taken.scopes[RASTERIZE].total);
        });
    }
}
