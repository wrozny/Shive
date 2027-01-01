# Delegated agents use the newest Codex and follow the skills of the project

## Why

- GPT-6.3-Astra and GPT-6.2-Sol were missing. OpenAI offers a model only to versions of Codex that know it. The `codex` on the PATH was 0.163.0, while the Codex app had brought 0.180.0 in a folder of its own.
- Each program loads only the guides of its own maker. Codex does not see `.claude/skills` and `CLAUDE.md`, so the same task was done by other rules.

## What changes

- Of the copies of Codex on the PATH and in its desktop app, Shive uses the newest, for the models and for the work.
- Each window asks for the models once by itself when the dialog is opened first, so new ones appear without *Check available models*.
- The prompt names the instruction files and the skills of the project, and asks to follow every skill that fits.

## Impact

- Specs: `desktop-app`. Extends *Delegation* and *Available models* of `delegation`.
- Not included: skills that the owner has installed for the other program only.
