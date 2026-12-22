# NSH Glyph Blocks

A standalone TSX showcase of full-page blocks composed from the existing
`nsh-glyph` components:

- SaaS dashboard: sidebar navigation, metrics, projects, billing usage and activity.
- AI agent workspace: conversation, visible trace, artifacts and approval guardrails.
- Login and sign-up: authentication forms with workspace context panels.

```sh
nsh run examples/blocks --target web
nsh check examples/blocks
nsh test examples/blocks
```

No new component primitives live here. Every visible control comes from
`nsh-glyph`; this app only supplies page composition, copy and example state.

Routes are registered in `App.tsx` and restored from `UrlScheme`:

- `/blocks/saas` — SaaS dashboard
- `/blocks/ai-agent` — AI agent workspace
- `/blocks/login` — sign-in block
- `/blocks/signup` — account-creation block

`readBlockAddress` accepts the aliases `ai` for `/blocks/ai-agent` and
`register` for `/blocks/signup`, falling back to `saas`.
