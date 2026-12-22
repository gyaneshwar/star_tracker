# Vanilla TypeScript + Vite, no UI framework

The frontend is a small set of panels (timer, TODO, check-in, calendar, log-off), and the project prioritises "keep it simple and stupid," easy editing, and a low file count. We chose **vanilla TypeScript + Vite with no UI framework**, because a framework adds a dependency and state-management layer for little benefit at this scale.

**Considered Options**:
- **React / Vue / Svelte** — rejected because they add build and state complexity and file count without enough UI complexity to justify it.

**Consequences**:
- Manual DOM updates and imperative state handling.
- UI code stays imperative rather than declarative.
