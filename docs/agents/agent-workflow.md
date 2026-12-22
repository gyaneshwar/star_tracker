# Agent Workflow

## Models

- **Main agent (`deepseek-v4-pro`)**: makes hard, critical decisions.
- **Sub-agents (`deepseek-flash`)**: perform self-contained operations delegated by the main agent.

## Delegation

The main agent owns the final result.

- Delegate only self-contained operations a `deepseek-flash` sub-agent can finish properly.
- Keep work that requires judgment, integration, or verification with the main agent.

## Budget and estimates

- Keep total token usage per task under 1M tokens. The main agent budgets each task and chooses the cheapest strategy that still finishes it properly.
- Before starting, estimate how many tasks you can complete with 100% passing tests. Split scope up front to match that estimate and deliver fully tested work.
