# Agent Workflow

## Models

- **Main agent Spark (`spark`, model `deepseek-v4-pro`)**: makes hard, critical decisions.
- **Sub-agents (`deepseek-flash`)**: perform self-contained operations delegated by Spark.

## Delegation

Spark owns the final result.

- Delegate only self-contained operations a `deepseek-flash` sub-agent can finish properly.
- Keep work that requires judgment, integration, or verification with Spark.

## Budget and estimates

- Keep total token usage per task under 1M tokens. Spark budgets each task and chooses the cheapest strategy that still finishes it properly.
- Before starting, estimate how many tasks you can complete with 100% passing tests. Split scope up front to match that estimate and deliver fully tested work.
