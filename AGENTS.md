# Agent Guidelines

## This File

- Keep this file in telegraph style: short, direct bullets; no filler or unnecessary prose.

## Git and Commits

- Use [Conventional Commits](https://www.conventionalcommits.org/), e.g. `feat: add keyboard note playback`.
- Keep commits small, coherent, and limited to related changes.
- Commit completed logical units without prompting.
- Run relevant tests and checks before committing when available.
- Commit all intended changes before finishing.
- Leave unrelated pre-existing changes untouched and uncommitted.

## Code Comments

- Prefer clear names and self-explanatory code.
- Comment only intent, constraints, trade-offs, or other information not clear from the code.
- Do not restate what the code does.
- Update or remove stale comments.

## Testing

- Prefer TDD: red, green, refactor.
- Test observable behavior through public interfaces.
- Avoid mocking project-owned code.
- Prefer real internal collaborators.
- Reserve test doubles for external, platform, or nondeterministic boundaries.
- If TDD is impractical, explain why; still add appropriate tests.
