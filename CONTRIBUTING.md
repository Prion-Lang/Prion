# Contributing to Prion

Thanks for your interest. Prion is early: the syntax is not frozen and the language design is still being settled, which shapes what kinds of contributions are useful right now.

中文讨论同样欢迎 — feel free to write in Chinese.

## Where to ask

- **Questions about installing, syntax, or an error message**: the Q&A category of Discussions. A pinned thread, "How to make a first contribution", is the place to start if you want to help but do not know where.
- **A reproducibility question about a bug**: open an issue; the template asks what you ran and what the compiler printed.
- There is no service-level agreement: the maintainer has a day job, so expect a reply within a few working days, not hours. A question left unanswered for a week is a failure on the maintainer's side, not yours — post again in the thread.

## What is welcome

- Bug reports, with a minimal reproduction.
- Documentation fixes: typos, wrong examples, unclear wording. These can go straight to a pull request.
- Examples: a program that works, or one that should work and does not. `examples/` exists for this.
- Benchmarks and comparison harnesses under `bench/`.
- Tests and conformance cases under `tests/`.
- Tooling around the language, such as editor support or build helpers. Open an issue first so the shape can be agreed on.

## What is not accepted

Language and syntax proposals. The syntax is not frozen, so accepting a proposal would commit the project to an interface that may later be removed.

## Before you open a pull request

Open an issue describing the change. Pure fixes — a typo, an example that does not run — can go straight to a pull request. Anything that changes compiler behavior needs agreement first, otherwise the work may be turned down after it is written.

## What a pull request can change

A pull request may touch `compiler/`, `docs/`, `examples/`, `tests/`, `bench/`, and the READMEs. A check enforces this, and it is required before a merge: a change outside those paths stays blocked.

| Path | Who may change it |
|---|---|
| `compiler/` | anyone, after agreeing on the change in an issue |
| `docs/` | anyone; typo and example fixes need no issue |
| `examples/`, `tests/`, `bench/` | anyone |
| `README.md`, `README.zh-CN.md` | anyone, for corrections; the maintainer writes positioning |
| `CHANGELOG.md`, `.github/`, `LICENSE`, `SECURITY.md`, this document | the maintainer only |

An automated dependency update may also touch workflow files.

## Who can do what

Having a change merged makes you a **contributor** in the sense GitHub counts contributions: your commits appear in the repository's history. It grants no permissions, and it is not an invitation to collaborate.

| Role | How it is granted | What it allows |
|---|---|---|
| Reader | automatic, for any public repository | read, open issues, open pull requests from a fork |
| Contributor | automatic, once a commit is in the history | nothing beyond the above; a statistic |
| Collaborator | invited by the maintainer | write access, at a level the maintainer picks |
| Maintainer | the repository owner | merge, change settings |

Merging a pull request changes exactly one thing for its author: their later pull requests no longer wait for a maintainer to start the checks. Their permissions do not change. Pull requests are merged by the maintainer, and a pull request author cannot approve their own.



See the Building section of the README. LLVM is the only backend and is linked statically:

```
cd compiler
cargo build --release -p prionc
```

Before and after a change, compile and run a small program to confirm the expected behavior.

## Commit sign-off

Every commit carries a `Signed-off-by` line. `git commit -s` adds it:

```
git commit -s -m "your message"
```

The line states that you wrote the change, or have the right to submit it, and that you license it under Apache-2.0, matching the license the project is distributed under.

## Use of AI assistants

AI assistance is allowed, with disclosure:

- Using an assistant to answer questions, analyze, review, or refine is fine, and needs no disclosure.
- A change whose code was **created** by a model is accepted when you can explain, in your own words, what it does and why. Say so in the pull request. "I checked it" is not an explanation; if your explanation does not match the code, a maintainer will ask again, and may close the pull request.
- Do not post model-generated issue text, review comments, or documentation as your own words. Documentation and comments that only restate what a model produced are not accepted.
- Your contributions are your responsibility. Blame cannot be placed on a model.
- Nobody has to use an assistant to contribute here.

## Conduct

Be civil. Disagreement about design is expected and welcome; personal attacks are not.
