use std::collections::HashSet;
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
enum Theme { Light, Dark, Paper }
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
struct Editor { saved: Theme, draft: Theme, previous: Option<Theme> }
#[derive(Clone, Copy)]
enum Action { Preview(Theme), Save, Discard, Undo }
use Action::*;
use Theme::*;
const ACTIONS: [Action; 6] = [Preview(Light), Preview(Dark), Preview(Paper), Save, Discard, Undo];

impl Editor {
    fn clean(theme: Theme) -> Self { Self{saved:theme,draft:theme,previous:None} }
    fn step(self, a: Action) -> (Self, &'static str) {
        let dirty = self.saved != self.draft;
        match a {
            Preview(draft) => (Self{draft,..self},"Preview changed"),
            Discard => (Self{draft:self.saved,..self},"Preview reset"),
            Save if dirty => (Self{saved:self.draft,draft:self.draft,previous:Some(self.saved)},"Saved"),
            Save => (self,"No changes to save"),
            Undo if dirty => (self,"Save or discard your preview before undoing"),
            Undo => match self.previous {
                Some(theme) => (Self::clean(theme),"Previous theme restored"),
                None => (self,"Nothing to undo"),
            },
        }
    }
}
fn main() {
    let first = Editor::clean(Light);
    let mut seen = HashSet::from([first]);
    let mut todo = vec![first];
    let mut steps = 0;
    while let Some(old) = todo.pop() {
        for a in ACTIONS {
            let (new, feedback) = old.step(a);
            assert!(!feedback.is_empty());
            match a {
                Save => {
                    assert_eq!(new.saved, old.draft);
                    assert_eq!(new.draft, old.draft);
                    assert_eq!(new.step(Save).0, new);
                    if old.draft != old.saved {
                        assert_eq!(new.step(Undo), (Editor::clean(old.saved), "Previous theme restored"));
                    } else { assert_eq!(new,old); }
                }
                Undo => {
                    if old.draft != old.saved || old.previous.is_none() {
                        assert_eq!(new,old);
                        assert_ne!(feedback,"Previous theme restored");
                    }
                }
                Preview(_) | Discard => {
                    assert_eq!((new.saved,new.previous),(old.saved,old.previous));
                    if matches!(a, Discard) { assert_eq!(new.draft,new.saved); }
                }
            }
            if seen.insert(new) { todo.push(new); }
            steps += 1;
        }
    }
    assert_eq!(seen.len(),27);
    assert_eq!(Editor{saved:Dark,draft:Paper,previous:Some(Light)}.step(Undo).0.draft,Paper);
    println!("{} reachable editor states and {steps} transitions verified",seen.len());
}
