# Agent Workflow

## Models

- **Spark** (main agent, model `deepseek-v4-pro`): makes hard, critical decisions and owns the final result.
- **Sub-agents** (model `deepseek-flash`): perform self-contained operations delegated by Spark.

## Effort — ask first

Before any work starts, ask the user for the thinking effort level — `low`, `medium`, or `high` — and wait for the answer.

- **Spark**: always ask for Spark's effort level before starting a task, and run the main session at the level the user picks.
- **Sub-agents**: always ask for the sub-agents' effort level as well, even when Spark's level is already picked, and run every sub-agent in the task at the level the user picks.

Wait for the user's answers to both before starting work.

## Delegation

Spark owns the final result.

- Delegate only self-contained operations a `deepseek-flash` sub-agent can finish properly.
- Keep judgment, integration, and verification with Spark.

## Budget

Each task runs between **100,000 and 500,000 tokens**.

- Allocate at least 100,000 tokens per task.
- Stay within the 500,000-token ceiling; when an estimate would exceed it, split the work into smaller tasks or stop and ask the user.

A task is done when its tests pass and its total token usage sits inside the budget.

## Estimates

Before starting, estimate how many tasks you can complete with 100% passing tests. Split scope up front to match that estimate and deliver fully tested work.
