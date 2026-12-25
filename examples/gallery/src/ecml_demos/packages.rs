use crate::package_demos::{Metric, plot};
use eframe::egui::{Response, Ui};
use egui_component::{ecml, icon::lucide};

/// What the templates of the packages' examples read. A package never sees it: the
/// templates pass the package's components what they need.
#[derive(ecml::Bind)]
#[view(
    package = egcpkg_dnd::package(),
    package = egcpkg_grid_layout::package(),
    package = egcpkg_message_scroll::package()
)]
#[bind(grip = lucide::GRIP_VERTICAL)]
pub struct State {
    /// What was dropped last, and where in the list, for the handler that moves it.
    #[model]
    pub dropped: String,
    #[model]
    pub index: i32,
    #[list]
    pub lists: Vec<List>,
    #[bind]
    pub trashed: i32,
    /// Where the panels are, as JSON; empty until the first are placed.
    #[model]
    pub layout: String,
    #[list]
    pub panels: Vec<Panel>,
    #[list]
    pub messages: Vec<Message>,
    #[model]
    pub draft: String,
    /// The dashboard that mixes the packages with egui_plot.
    #[model]
    pub dashboard: String,
    #[list]
    pub metrics: Vec<Shown>,
    #[model]
    pub range: String,
}
#[derive(ecml::Bind)]
pub struct List {
    #[key]
    pub id: u32,
    #[list]
    pub items: Vec<Item>,
}
#[derive(ecml::Bind)]
pub struct Item {
    #[key]
    #[bind]
    pub name: String,
}
#[derive(ecml::Bind)]
pub struct Panel {
    #[key]
    #[bind]
    pub name: String,
}
#[derive(ecml::Bind)]
pub struct Message {
    #[key]
    pub id: usize,
    #[bind]
    pub mine: bool,
    #[bind]
    pub text: String,
}
/// A metric, and whether it is on the chart.
#[derive(ecml::Bind)]
pub struct Shown {
    #[key]
    #[bind]
    pub name: String,
    #[model]
    pub on: bool,
}

#[ecml::bind]
impl State {
    /// A drop on the list `id`: takes the item from where it was, then puts it in place.
    #[on("lists.move_item")]
    fn move_item(&mut self, id: &u32) {
        let at = usize::try_from(self.index).unwrap_or(0);
        if let Some(item) = self.take_item()
            && let Some(list) = self.lists.iter_mut().find(|l| l.id == *id)
        {
            list.items.insert(at.min(list.items.len()), item);
        }
    }
    #[on]
    fn trash(&mut self) {
        if self.take_item().is_some() {
            self.trashed += 1;
        }
    }
    fn take_item(&mut self) -> Option<Item> {
        self.lists.iter_mut().find_map(|list| {
            let at = list.items.iter().position(|i| i.name == self.dropped)?;
            Some(list.items.remove(at))
        })
    }

    #[on]
    fn send(&mut self) {
        let text = std::mem::take(&mut self.draft);
        self.messages.push(Message {
            id: self.messages.len(),
            mine: true,
            text,
        });
    }

    #[on]
    fn chart_dropped(&mut self) {
        if let Some(metric) = self.metrics.iter_mut().find(|m| m.name == self.dropped) {
            metric.on = true;
        }
    }
    /// Another library's widget, as `<x-plot>`.
    #[widget("plot")]
    fn chart(ui: &mut Ui, cx: &mut ecml::Cx<Self>) -> Response {
        let state = cx.state();
        let on = |metric: &Metric| {
            state
                .metrics
                .iter()
                .any(|m| m.on && m.name == metric.name())
        };
        let shown: Vec<Metric> = Metric::ALL.into_iter().filter(on).collect();
        let minutes = state.range.parse().unwrap_or(30);
        plot(ui, &shown, minutes)
    }
}

impl super::Demo for State {
    fn builder() -> ecml::Builder<Self> {
        ecml::View::<Self>::derived()
    }
    fn initial() -> Self {
        let list = |id, names: &[&str]| List {
            id,
            items: names
                .iter()
                .map(|n| Item {
                    name: n.to_string(),
                })
                .collect(),
        };
        let message = |(id, (mine, text)): (usize, (bool, &str))| Message {
            id,
            mine,
            text: text.to_owned(),
        };
        Self {
            dropped: String::new(),
            index: 0,
            lists: vec![list(0, &["Apple", "Banana", "Cherry"]), list(1, &["Date"])],
            trashed: 0,
            layout: String::new(),
            panels: ["Visitors", "Orders", "Log"]
                .map(|name| Panel { name: name.into() })
                .into(),
            messages: [
                (false, "Hello! Send me a message."),
                (true, "Is this chat a template?"),
                (false, "Yes. Edit it below, and the messages stay."),
            ]
            .into_iter()
            .enumerate()
            .map(message)
            .collect(),
            draft: String::new(),
            dashboard: String::new(),
            metrics: Metric::ALL
                .map(|metric| Shown {
                    name: metric.name().into(),
                    on: metric == Metric::Cpu,
                })
                .into(),
            range: "30".into(),
        }
    }
}
