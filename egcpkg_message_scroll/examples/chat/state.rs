//! The chat both examples draw: the messages, the draft, and a reply that streams in.

pub struct Message {
    pub id: u64,
    pub mine: bool,
    pub text: String,
    /// Follows a message from the same sender.
    pub continued: bool,
}

/// A reply coming in a few characters at a time, as from a model.
struct Stream {
    id: u64,
    reply: &'static str,
    /// When it started, in egui's time.
    start: Option<f64>,
}

#[derive(Default)]
pub struct State {
    pub messages: Vec<Message>,
    pub draft: String,
    next_id: u64,
    /// Older messages still to load when the top is reached.
    history: u32,
    /// How many older messages have been loaded so far.
    loaded: u32,
    stream: Option<Stream>,
    replies: usize,
}

/// The assistant's replies, in Markdown: `rust_chat` draws them with
/// `egui_component::markdown`, and `chat` shows them as text, which reads the same.
const REPLIES: [&str; 3] = [
    "Streaming replies are where scroll handling usually breaks. While you are at the \
     bottom, the list **follows each new line** as it arrives, so the latest text always \
     lands in view.\n\nScroll up and following stops at once:\n\n\
     - what you are reading stays still, however much arrives below;\n\
     - the round button at the bottom takes you back, and following starts again from \
     there.",
    "Older messages load when you reach the top, and they are inserted above what you are \
     reading without moving it. Only the rows near the view are drawn, so a long history \
     costs about as much as a short one.\n\n\
     ```rust\nvirtual_list::render(ui, \"messages\", options, messages, |m| m.id, row);\n```",
    "Each part can be swapped: keep the list and the layout of a message, and draw the \
     bubble yourself, or replace the button back to the latest message with your own.\n\n\
     > [!TIP]\n> Pass `jump_button(false)` and draw `Part::Jump` to use your own button.",
];

/// Characters of a streaming reply shown per second.
const STREAM_SPEED: f64 = 90.0;

impl State {
    pub fn empty(&self) -> bool {
        self.messages.is_empty()
    }
    pub fn streaming(&self) -> bool {
        self.stream.is_some()
    }

    fn message(&mut self, mine: bool, text: String) -> Message {
        self.next_id += 1;
        Message {
            id: self.next_id,
            mine,
            text,
            continued: false,
        }
    }
    fn push(&mut self, mine: bool, text: String) -> u64 {
        let mut message = self.message(mine, text);
        message.continued = self.messages.last().is_some_and(|m| m.mine == mine);
        let id = message.id;
        self.messages.push(message);
        id
    }

    /// Sends the draft, and starts the reply.
    pub fn send(&mut self) {
        let text = self.draft.trim().to_owned();
        if text.is_empty() || self.streaming() {
            return;
        }
        self.draft.clear();
        self.push(true, text);
        let id = self.push(false, String::new());
        self.stream = Some(Stream {
            id,
            reply: REPLIES[self.replies % REPLIES.len()],
            start: None,
        });
        self.replies += 1;
    }

    /// Starts a new chat.
    pub fn clear(&mut self) {
        *self = Self {
            next_id: self.next_id,
            ..Self::default()
        };
    }

    /// Fills the chat with a long conversation, and more to load above it.
    pub fn load_long(&mut self) {
        self.clear();
        for n in 0..10_000u32 {
            let mine = n.is_multiple_of(3);
            let text = if n % 7 == 6 {
                format!(
                    "Message {n}. A longer one, which wraps onto a few lines so the rows \
                     differ in height, as they do in a real chat."
                )
            } else {
                format!("Message {n}.")
            };
            self.push(mine, text);
        }
        self.history = 5_000;
    }

    /// Inserts a page of older messages above the others.
    pub fn load_older(&mut self) {
        let page = self.history.min(50);
        if page == 0 {
            return;
        }
        let mut older: Vec<Message> = (0..page)
            .map(|k| {
                let n = self.loaded + page - k;
                self.message(n.is_multiple_of(2), format!("Older message -{n}."))
            })
            .collect();
        for k in 1..older.len() {
            older[k].continued = older[k].mine == older[k - 1].mine;
        }
        if let (Some(last), Some(first)) = (older.last(), self.messages.first_mut()) {
            first.continued = first.mine == last.mine;
        }
        self.history -= page;
        self.loaded += page;
        self.messages.splice(0..0, older);
    }

    /// Moves the streaming reply on to `time`; true while it is still streaming.
    pub fn tick(&mut self, time: f64) -> bool {
        let Some(stream) = &mut self.stream else {
            return false;
        };
        let start = *stream.start.get_or_insert(time);
        let shown = ((time - start) * STREAM_SPEED) as usize;
        let text: String = stream.reply.chars().take(shown).collect();
        let done = text.len() == stream.reply.len();
        let id = stream.id;
        if let Some(message) = self.messages.iter_mut().rev().find(|m| m.id == id) {
            message.text = text;
        }
        if done {
            self.stream = None;
        }
        !done
    }
}
