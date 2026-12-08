"""Reversible edits to a local reading-view theme; no external side effects."""
from dataclasses import dataclass, replace

ACTIONS = ("light", "dark", "paper", "save", "discard", "undo")


@dataclass(frozen=True)
class Editor:
    saved: str = "light"
    draft: str = "light"
    previous: str | None = None

    def step(self, action):
        if action in ACTIONS[:3]:
            return replace(self, draft=action), "Preview changed"
        dirty = self.saved != self.draft
        if action == "discard":
            return replace(self, draft=self.saved), "Preview reset"
        if action == "save":
            if dirty:
                return Editor(self.draft, self.draft, self.saved), "Saved"
            return self, "No changes to save"
        if action == "undo":
            if dirty:
                return self, "Save or discard your preview before undoing"
            if self.previous is not None:
                return Editor(self.previous, self.previous), "Previous theme restored"
            return self, "Nothing to undo"
        raise ValueError(action)


def self_test():
    # Independent properties for every reachable transition, not just happy paths.
    todo = [Editor()]
    seen = set(todo)
    steps = 0
    for old in todo:
        for action in ACTIONS:
            new, feedback = old.step(action)
            assert feedback and new.draft in ACTIONS[:3] and new.saved in ACTIONS[:3]
            if action != "save" and action != "undo":
                assert new.saved == old.saved and new.previous == old.previous
            if action == "discard":
                assert new.draft == new.saved
            if action == "save":
                assert new.saved == old.draft == new.draft
                assert new.step("save")[0] == new
                if old.draft != old.saved:
                    restored, message = new.step("undo")
                    assert (restored.saved, restored.draft, restored.previous) == (old.saved, old.saved, None)
                    assert message == "Previous theme restored"
                else:
                    assert new == old
            if action == "undo" and (old.draft != old.saved or old.previous is None):
                assert new == old and feedback != "Previous theme restored"
            if new not in seen:
                seen.add(new)
                todo.append(new)
            steps += 1
    assert len(seen) == 27
    assert Editor("dark", "paper", "light").step("undo")[0].draft == "paper"
    print(f"{len(seen)} reachable editor states and {steps} transitions verified")


if __name__ == "__main__":
    self_test()
