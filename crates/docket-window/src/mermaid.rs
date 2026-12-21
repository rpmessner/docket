//! One document's Mermaid previews. A result is only delivered to the visit that queued it.
mod native;
mod source;
mod view;
pub(super) use source::Source;

use std::{collections::BTreeMap, sync::Arc};

use gpui::{AppContext, Bounds, Context, Pixels, RenderImage};
use merman::OperationControl;

use crate::{
    Shell,
    markdown::{Block, Kind},
    theme::Theme,
};

docket_fsm::machine! {
    states { Closed, Drawing, Drawn, TooLarge, ParseError, Stopped }
    events { Admit, Reject, Ready, TooComplex, SyntaxError, Stop, Toggle, Repaint }
    effects { ToggleCode }
    refusals { OutOfPhase }
    transitions {
        Closed + Admit => Drawing;
        Closed + Reject => TooLarge;
        Drawing + Ready => Drawn;
        Drawing + TooComplex => TooLarge;
        Drawing + SyntaxError => ParseError;
        Drawing + Stop => Stopped;
        Drawing + Toggle => Drawing / [ToggleCode];
        Drawn + Toggle => Drawn / [ToggleCode];
        TooLarge + Toggle => TooLarge / [ToggleCode];
        Stopped + Toggle => Stopped / [ToggleCode];
        Drawing|Drawn|Stopped + Repaint => Drawing;
    }
    refuse {
        Drawing|Drawn|TooLarge|ParseError|Stopped + Admit => OutOfPhase;
        Drawing|Drawn|TooLarge|ParseError|Stopped + Reject => OutOfPhase;
        Closed|Drawn|TooLarge|ParseError|Stopped + Ready => OutOfPhase;
        Closed|Drawn|TooLarge|ParseError|Stopped + TooComplex => OutOfPhase;
        Closed|Drawn|TooLarge|ParseError|Stopped + SyntaxError => OutOfPhase;
        Closed|Drawn|TooLarge|ParseError|Stopped + Stop => OutOfPhase;
        Closed|ParseError + Toggle => OutOfPhase;
        Closed|TooLarge|ParseError + Repaint => OutOfPhase;
    }
}

const SOURCE_BYTES: usize = 32 * 1024;
// Bounds retained textures for a visit, not just CPU work for one diagram.
const DOCUMENT_PIXELS: u32 = 24_000_000;

#[derive(Debug)]
enum Drawing {
    Ready(Arc<RenderImage>),
    TooLarge,
    ParseError(String),
    Stopped,
}

struct Preview {
    phase: State,
    source: Option<Arc<str>>,
    drawing: Option<Drawing>,
    code_open: bool,
    measured: Option<(State, Bounds<Pixels>)>,
}

impl Preview {
    fn new(source: Option<Arc<str>>) -> Self {
        let mut preview = Self {
            phase: State::Closed,
            source,
            drawing: None,
            code_open: false,
            measured: None,
        };
        preview.apply(if preview.source.is_some() {
            Event::Admit
        } else {
            Event::Reject
        });
        preview
    }

    fn apply(&mut self, event: Event) -> bool {
        let Ok(transition) = step(self.phase, event) else {
            return false;
        };
        self.phase = transition.to;
        for effect in transition.effects {
            match effect {
                Effect::ToggleCode => self.code_open = !self.code_open,
            }
        }
        true
    }

    fn finish(&mut self, drawing: Drawing) {
        let event = match &drawing {
            Drawing::Ready(_) => Event::Ready,
            Drawing::TooLarge => Event::TooComplex,
            Drawing::ParseError(_) => Event::SyntaxError,
            Drawing::Stopped => Event::Stop,
        };
        if self.apply(event) {
            self.drawing = Some(drawing);
        }
    }
}

struct Job {
    // None means the worker is still in flight but its document or theme has gone away.
    index: Option<usize>,
    control: OperationControl,
}

impl Drop for Job {
    fn drop(&mut self) {
        self.control.cancel();
    }
}

#[derive(Default)]
pub(super) struct Reader {
    previews: BTreeMap<usize, Preview>,
    active: Option<Job>,
    palette: Option<native::Palette>,
    used_pixels: u32,
}

impl Reader {
    pub(super) fn replace(&mut self, blocks: &[Block]) {
        self.cancel();
        self.previews.clear();
        self.used_pixels = 0;
        for (index, block) in blocks.iter().enumerate() {
            let Kind::Mermaid(fence) = &block.kind else {
                continue;
            };
            let source = (fence.text.len() <= SOURCE_BYTES).then(|| Arc::clone(&fence.text));
            self.previews.insert(index, Preview::new(source));
        }
    }

    pub(super) fn cancel(&mut self) {
        if let Some(job) = self.active.as_mut() {
            job.index = None;
            job.control.cancel();
        }
    }

    fn complete(&mut self, result: Drawing) {
        let Some(job) = self.active.take() else {
            return;
        };
        let Some(preview) = job.index.and_then(|i| self.previews.get_mut(&i)) else {
            return;
        };
        let result = if let Drawing::Ready(image) = result {
            let size = image.size(0);
            let pixels = u32::from(size.width).saturating_mul(u32::from(size.height));
            let total = self.used_pixels.saturating_add(pixels);
            if total > DOCUMENT_PIXELS {
                Drawing::TooLarge
            } else {
                self.used_pixels = total;
                Drawing::Ready(image)
            }
        } else {
            result
        };
        preview.finish(result);
    }

    fn palette(&mut self, theme: Theme) -> native::Palette {
        let palette = native::Palette {
            dark: !theme.is_light(),
            well: theme.well,
        };
        if self.palette != Some(palette) {
            self.palette = Some(palette);
            self.cancel();
            self.used_pixels = 0;
            for preview in self.previews.values_mut() {
                if preview.apply(Event::Repaint) {
                    preview.drawing = None;
                }
            }
        }
        palette
    }
}

impl Shell {
    pub(super) fn prepare_mermaid(&mut self, theme: Theme, cx: &mut Context<Self>) {
        let reader = &mut self.mermaid;
        let palette = reader.palette(theme);
        if reader.active.is_some() {
            return;
        }
        let Some((index, source)) = reader.previews.iter().find_map(|(&index, preview)| {
            (preview.phase == State::Drawing)
                .then(|| preview.source.clone().map(|source| (index, source)))
                .flatten()
        }) else {
            return;
        };
        let control = OperationControl::new();
        reader.active = Some(Job {
            index: Some(index),
            control: control.clone(),
        });
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_spawn(async move { native::draw(&source, palette, control) })
                .await;
            drop(this.update(cx, |shell, cx| {
                shell.mermaid.complete(result);
                cx.notify();
            }));
        })
        .detach();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_late_result_cannot_change_the_next_documents_fence_at_the_same_index() {
        let mut reader = Reader::default();
        reader.replace(&crate::markdown::document(
            "```mermaid\nflowchart LR\nA --> B\n```",
        ));
        let control = OperationControl::new();
        reader.active = Some(Job {
            index: Some(0),
            control: control.clone(),
        });
        reader.replace(&crate::markdown::document(
            "```mermaid\nflowchart LR\nC --> D\n```",
        ));
        assert!(control.is_cancelled());
        reader.complete(Drawing::ParseError("old diagnostic".into()));
        let current = reader.previews.get(&0).expect("second document fence");
        assert_eq!(current.phase, State::Drawing);
        assert!(current.drawing.is_none());
    }

    #[test]
    fn drawing_can_finish_without_closing_source() {
        let mut preview = Preview::new(Some("flowchart LR\nA --> B".into()));
        assert!(preview.apply(Event::Toggle));
        preview.finish(Drawing::Stopped);
        assert_eq!(preview.phase, State::Stopped);
        assert!(preview.code_open);
        assert!(TABLE.iter().any(|row| row.event == Event::Toggle));
        assert!(mermaid().contains("Drawing --> Drawn: Ready"));
    }
}
