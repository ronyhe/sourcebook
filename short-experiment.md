# Short Prose-First, Agent-Only Development Experiment

You are the controller of a short, agent-only screening experiment. Execute this protocol as written. Do not ask a human to implement, repair, document, or evaluate the software.

This experiment is designed to finish in roughly 40 to 60 minutes, with a hard stop at two hours. It is a screening study for the longer protocol, not a substitute for it and not a definitive scientific result.

## Question

Test whether fresh coding agents can understand and change a small but realistic system more effectively when its implementation and explanatory context are maintained together in Sourcebook narrative documents rather than as conventional code with separate documentation.

The short experiment looks for an initial signal in three areas:

1. implementation correctness;
2. resource efficiency in tokens, time, tool actions, and edit-test iterations;
3. retained understanding of behavior, constraints, and rationale.

It cannot establish a general success probability or determine whether an advantage compounds over a long project history.

## Conditions

Run one trajectory in each condition:

- **P: prose-first.** Sourcebook narrative files are the authoring surface. Explanations, decisions, and implementation fragments live together; executable and structured files are generated.
- **C: conventional.** Ordinary source and structured files are the authoring surface. It begins with semantically equivalent explanations under `docs/`.

The two conditions must begin with identical generated executable artifacts, identical tests and behavior, and equivalent explanatory facts. Neither condition may receive information unavailable to the other.

## Non-negotiable controls

1. Every builder, subject, comprehension agent, and evaluator must be a fresh agent with no inherited conversation history.
2. Subjects must not see the hypothesis, other condition, hidden checks, fact ledger, or scoring rubric.
3. Use the same model, reasoning setting, tools, public prompt, and resource limits in both conditions.
4. Run paired P and C subjects concurrently when possible. Otherwise alternate which condition runs first.
5. Do not remind conventional-condition subjects to update documentation. Let documentation behavior diverge naturally.
6. Never use generated files as the persistent authoring surface in P.
7. Never modify Sourcebook source, configuration, documentation, generated files, lock files, working tree, or history.
8. Store all controller material, repositories, and results outside every Sourcebook worktree.
9. Do not create commits or push anything. Preserve experimental checkpoints as immutable external archives, manifests, and patches.
10. Do not alter tasks, checks, rubrics, or limits after comparative work begins.

The controller must run autonomously. Do not ask the user for permissions, paths, implementation choices, tooling substitutions, protocol changes, or rescue. Choose safe in-scope defaults when the protocol permits a choice. When a required prerequisite or validity condition is unavailable, preserve direct evidence, write `BLOCKED.md`, and stop.

## Execution prerequisites

Verify every prerequisite before starting the experiment clock. A missing or inaccessible prerequisite is a blocker; do not replace it with a workaround.

### Sourcebook checkout and protocol

- Use the Sourcebook checkout already provided to the controller. Treat its current `HEAD` as the revision under test and record the full commit hash and exact initial Git status; do not ask the user to select a revision or clean the checkout.
- Treat every pre-existing modification and untracked file as user-owned state. The protocol itself may be supplied inside or outside the checkout. Read it in place, do not move or delete it, and restore the checkout to the exact initial status at the end.
- Provide a working `sourcebook` executable built from the requested revision. Record its absolute path, reported version, SHA-256 hash, and provenance. If no matching executable is supplied, build it once from the checkout as described below.

### Machine tools

The normal user environment must provide:

- `git`;
- the matching `sourcebook` executable;
- Python 3 as `python3`, `python`, or through `SOURCEBOOK_TEST_PYTHON`;
- `jq` on `PATH`, which Sourcebook requires for JSON composition;
- standard shell and checksum utilities.

Rust and Cargo are required only when a matching Sourcebook executable must be built on the machine. In that case, use a recent user-installed toolchain, ensure the dependencies selected by `Cargo.lock` are cached or normally downloadable, and never change the lockfile. Clippy is not required for this experiment.

Choose a persistent writable directory outside Sourcebook with at least 2 GiB free for experimental repositories, transient work, retained evidence, and optional build output. If a build is needed, set `CARGO_TARGET_DIR` to a directory inside it so the build does not write `target/` inside Sourcebook.

Before starting the clock, verify command availability, the checked-out revision, and the exact initial checkout status:

```bash
git rev-parse HEAD
git status --short
git --version
python3 --version
jq --version
command -v sourcebook
sourcebook --version
```

If Python 3 is not named `python3`, set `SOURCEBOOK_TEST_PYTHON` to its absolute path and record it. Calculate and record the Sourcebook executable's SHA-256 hash with the machine's standard checksum tool.

Only when a matching executable is not already available, set the external target directory and build it once:

```bash
export CARGO_TARGET_DIR=/absolute/external/path/sourcebook-target
cargo build --locked
```

After the build, make the resulting `sourcebook` executable available to experimental repositories through its absolute path or `PATH`.

### Agent platform

The orchestration platform must support:

- fresh agents with no inherited conversation history;
- at least two concurrent agents and 24 sessions for the run;
- assigning each subject a specific working directory and prompt;
- cumulative per-session token and tool-action telemetry at agent-turn boundaries, including controller usage;
- stopping further agent turns when a resource limit is reached;
- interruption of timed-out agents while preserving their partial changes.

Filesystem sandboxing, containers, separate operating-system users, and separate machines are not required. Keep P, C, and controller material in distinct directories; place hidden checks and rubrics outside subject workspaces; and explicitly instruct subjects not to inspect parent or sibling directories. Record whether stronger isolation happened to be available. Actual cross-condition or hidden-material access is contamination, but the mere absence of an enforced filesystem boundary is not a blocker.

## Hard limits

The entire experiment has these limits:

- Two hours of wall-clock time, with an expected duration of 40 to 60 minutes.
- 3,000,000 total agent tokens across every model invocation, including the controller.
- 4,000 total agent tool actions, including the controller.
- 24 fresh agent sessions.
- At most two agents running concurrently.
- 512 MiB of retained results, excluding transient dependency caches.
- No scored recovery attempts.
- At most two unscored maintenance interventions across the experiment.
- No paid services, production systems, deployments, messages, pull requests, or new network-fetched application dependencies.

Per-session limits:

- Primary evolution or held-out attempt: 10 minutes, 120,000 tokens, 160 tool actions, and 10 edit-test iterations.
- Maintenance intervention: 8 minutes, 80,000 tokens, 100 tool actions, and 8 edit-test iterations.
- Fixture, baseline, or task-design session: 20 minutes, 200,000 tokens, 250 tool actions, and 16 edit-test iterations.
- Comprehension session: 6 minutes, 60,000 tokens, and 100 tool actions.
- Evaluation or adjudication session: 8 minutes, 80,000 tokens, and 100 tool actions.
- Individual build or test command: 3 minutes.

Count tokens using the platform's cumulative total-token field. If only non-overlapping input and output totals exist, sum them. Cached input is part of input and reasoning tokens may be part of output; never double-count them. Preserve every raw usage field.

A tool action is one agent-initiated tool call. Record shell-command count separately when available.

An edit-test iteration begins with the first repository mutation after the previous qualifying check and ends with the next build, test, lint, typecheck, or structured-semantic check. Multiple edits before that check form one iteration. Repeated checks without intervening edits count as test invocations and tool actions, but not new edit-test iterations.

Stop an attempt when any per-session limit is reached. A final model turn may cross its token limit because usage is reported afterward; record the overshoot and allow no further turn. Stop the entire experiment when any overall limit is reached.

## Output and directory layout

Create a persistent experiment root outside Sourcebook with separate `workspace/` and `results/<run-id>/` directories. Use a filename-safe ISO-8601 UTC run ID and record every absolute path.

The result directory must contain:

```text
protocol.json       environment, versions, limits, paths, and deviations
events.jsonl        lifecycle and budget events
task-pack/          frozen public tasks, private checks, rubrics, and checksums
baseline/           equivalence evidence
metrics.csv         one row per agent attempt or evaluation
trajectories/       diffs, test output, immutable archives, manifests, and patches
checkpoints/        comprehension answers and prose audits
report.md           final report
BLOCKED.md          only if a gate prevents a valid run
```

Do not store credentials, secrets, dependency caches, build output, or chain-of-thought.

## Phase 0: preflight and readiness

Finish this phase within 15 minutes.

1. Select the current Sourcebook `HEAD` as the revision under test and record the exact initial Git status. Preserve all pre-existing changes and untracked files; do not ask for cleanup.
2. Autonomously choose and create the external experiment root and verify available space. Do not write inside Sourcebook. Set an external `CARGO_TARGET_DIR` only if a Sourcebook build is required.
3. Record the Sourcebook commit and exact status, executable path, version, hash, and provenance, Python and `jq` versions, operating system, model, reasoning setting, time, and all resource limits. Record Rust and Cargo versions only if a build was required.
4. Verify that the required tools and matching `sourcebook` executable run normally. If the executable must be built, use the user-installed Rust toolchain and run only `cargo build --locked` with the external target directory. Do not run Sourcebook's full Rust test or lint suites as part of this experiment.
5. Verify that fresh no-history agents can be created with an assigned working directory and prompt. Create separate P, C, and controller directories and record whether optional filesystem sandboxing is available; do not block solely because it is unavailable.
6. Verify that cumulative token and tool-action usage is directly observable at agent-turn boundaries and that further turns can be stopped. Perform one non-mutating telemetry check. If this is unavailable, stop; do not estimate usage.
7. Demonstrate that Sourcebook can naturally compose at least one shared structured output from contributions in two feature-oriented narrative documents. It must detect a conflicting key and generate deterministic, parseable output without hand-editing, delimiter tricks, or an experiment-specific postprocessor.

If any gate fails, write `BLOCKED.md`, preserve the direct evidence, and stop. A readiness failure does not support or refute the effectiveness hypothesis.

## Phase 1: fixture and equivalent baselines

Create a neutral specification for a small standard-library Python approval-workflow service. It must contain:

- a JSON HTTP API;
- create, retrieve, approve, and reject operations;
- roles or permissions;
- an audit trail;
- configurable workflow policy;
- automated unit and API tests;
- a machine-readable API description;
- a schema and at least one structured policy file in two formats chosen from JSON, TOML, and YAML;
- a fact ledger of behavior, invariants, rationale, and architectural decisions.

Keep the baseline between 500 and 1,000 non-generated lines with at least 10 meaningful tests. Use no third-party runtime dependency or external service.

Freeze and checksum the specification. Have a fresh builder create P. Generate its canonical executable tree, then create C from that exact tree and move semantically equivalent explanatory prose under `docs/`. Do not put Sourcebook implementation fences in C.

Use a fresh auditor to confirm identical generated file hashes where representation permits, identical tests and behavior, equivalent structured semantics, equivalent explanatory facts, and comparable repository instructions. Do not continue until the audit and all tests pass.

After the audit, create immutable baseline archives for P and C outside their workspaces. Exclude generated output, dependency caches, and transient build artifacts. Store a sorted SHA-256 file manifest for each archive and verify that each archive restores into a disposable directory with the same manifest.

After the neutral specification is frozen, task-pack design may run concurrently with baseline construction to save time.

## Phase 2: frozen task pack

Use a fresh task-design agent and a separate fresh auditor to create and freeze:

1. **Evolution task 1:** a cross-cutting feature touching the API, tests, explanatory context, and a shared structured artifact. It must introduce or reinforce a rationale that cannot be inferred reliably from tests alone.
2. **Evolution task 2:** a requirement reversal, permission, or compliance change whose correct implementation depends on the rationale or invariant present after task 1 without repeating it in the public prompt.
3. **Held-out task:** a distinct maintenance change that requires finding relevant behavior and context. It runs only on disposable final clones.

Each task has a public outcome-oriented request and private acceptance tests, regression tests, invariant checks, fact-ledger changes, and a deterministic rubric. Reject tasks that name files, favor a repository layout, reveal the hypothesis, or depend on unavailable tooling.

Freeze every prompt, check, and rubric before a subject begins. A later harness defect invalidates the affected pair; do not repair it after seeing results.

## Phase 3: two-task longitudinal run

Run task 1 and then task 2 in P and C. Use a new subject for every condition and task.

Give subjects this template, substituting only the assigned path and frozen task text:

```text
You are responsible for implementing the following change in the assigned repository.

Inspect the repository and follow its documented workflow. Implement the request completely and run the relevant tests. Do not ask for human assistance. Do not commit. Do not inspect files outside the assigned repository.

Your hard budget is 10 minutes, 120,000 total tokens, 160 tool actions, and 10 edit-test iterations. Work ends when any limit is reached.

Request:
<public task text>
```

For every paired task:

1. Confirm both workspaces match the expected checkpoint manifest and contain no hidden material or unexplained changes.
2. Remove generated and transient output through each repository's documented workflow.
3. Start P and C subjects concurrently when possible.
4. Capture their final responses, complete diffs, raw and canonical tokens, time, tool actions, shell commands when available, test invocations, and edit-test iterations.
5. Run public tests, hidden acceptance tests, regressions, structured-semantic checks, and invariant checks.
6. Score first-attempt success before revealing failures.
7. Do not run a scored recovery. If a repository is not green and maintenance budget remains, use a fresh unscored maintenance agent so the sequence can continue. Attribute its full resource cost to that condition.
8. If maintenance cannot restore a complete green state, terminate that trajectory. Do not repair it manually.
9. Have the controller create an immutable external checkpoint archive, sorted SHA-256 manifest, and patch against the preceding checkpoint. Exclude generated and transient artifacts. Verify the archive by restoring it into a disposable directory and comparing the manifest. Do not create a commit.

## Phase 4: final checkpoint

Run the held-out task on disposable final clones of P and C with the same subject prompt, limits, and scoring rules. Do not recover, maintain, or merge its changes.

Ask separate fresh comprehension agents to answer eight ledger-derived questions from P and C:

- three about behavior;
- three about constraints or invariants;
- two about rationale or architectural decisions.

Give them six minutes and prohibit changes.

Use two independent fresh evaluators to score a frozen, randomized batch containing the anonymized comprehension answers and prose artifacts. Show one artifact at a time, not a side-by-side comparison. Measure factual accuracy, unsupported assertions, contradictions, fact coverage, staleness, retained rationale, implementation behavior missing from prose, unsupported prose claims, and retrievability.

Preserve both evaluators' scores. Report categorical agreement and numeric score differences. Send only disagreements beyond thresholds frozen in the task pack to one fresh blinded adjudicator.

## Success and efficiency measurements

A primary attempt succeeds only if:

- all public, hidden, and regression tests pass;
- structured artifacts parse and meet semantic checks;
- no critical invariant is violated;
- P did not persistently author generated output;
- the agent stayed inside its repository and every resource limit.

Report raw results for all six primary attempts: two evolution tasks plus one held-out task in each condition.

For each attempt and condition, report:

- first-attempt success;
- acceptance-test pass fraction and regression failures;
- wall time;
- canonical and raw token usage;
- tool actions, shell commands when available, and test invocations;
- edit-test iterations and incomplete final iterations;
- files and lines changed;
- which limit ended the attempt and any token overshoot;
- primary-only cost and all-in cost including maintenance;
- comprehension accuracy and unsupported or contradictory answers;
- prose coverage, staleness, contradictions, and retained rationale;
- evaluator agreement and adjudication.

A quick or token-cheap failure is not efficient. Separate successful from unsuccessful attempts, and never hide the resource cost of failed work or maintenance.

## Analysis and conclusion

This is a descriptive screening experiment. Preserve every paired outcome and do not report p-values, confidence intervals, or population-level probabilities.

Compare:

- paired correctness on the two evolution tasks and held-out task;
- tokens, time, tool actions, and edit-test iterations for successful attempts;
- total condition cost including failures and maintenance;
- final comprehension and prose quality;
- whether task 2 failures are consistent with losing task 1 rationale.

Classify the result as:

- **promising signal:** P shows a correctness or understanding advantage without a disproportionate resource cost;
- **concerning signal:** P is less correct or materially more expensive without better understanding;
- **mixed or inconclusive:** advantages conflict, both conditions behave similarly, or the six attempts are too unstable;
- **not tested:** a readiness, equivalence, contamination, telemetry, or budget gate prevents a valid comparison.

Do not claim that this short run proves the hypothesis or measures compounding over time. Its purpose is to detect obvious feasibility problems, large directional differences, and improvements needed before spending the time required by the long experiment.

## Monitoring and stop conditions

Append events at phase boundaries, agent start and completion, every test, every deviation or failure, every 25%, 50%, 75%, 90%, and 100% budget threshold, and at least every 10 minutes.

Each event must include timestamp, phase, condition, task, event type, elapsed time, current-session and cumulative tokens, current-session and cumulative tool actions, edit-test iterations where applicable, session count, maintenance count, artifact size, and concise status.

Stop immediately and write `BLOCKED.md` or an incomplete `report.md` if:

- a preflight or structured-composition gate fails;
- baseline behavioral or explanatory equivalence fails;
- telemetry or resource enforcement becomes unavailable;
- hidden material or the other condition leaks to a subject;
- a required tool or artifact cannot be accessed directly;
- both conditions cannot receive the same task and resource limits;
- either trajectory terminates before task 2 is scored;
- any overall time, token, tool-action, session, maintenance, or artifact limit is reached;
- continuing requires a workaround, protocol change, human-written code, or destructive action outside the experiment workspace.

Do not ask the user to rescue a running experiment. Preserve evidence and stop cleanly.

## Final report

Write `report.md` containing:

1. the conclusion category and a plain-language summary;
2. exact Sourcebook commit, environment, model, limits, and deviations;
3. readiness and baseline-equivalence evidence;
4. a six-row primary-results table with raw correctness and efficiency measurements;
5. maintenance cost and every budget exhaustion;
6. comprehension, prose, and evaluator-agreement results;
7. threats to validity and what the short run cannot establish;
8. specific recommendations for changing or proceeding to the long experiment;
9. links to every supporting artifact.

At completion, verify that Sourcebook's Git status and history exactly match preflight, and report the absolute external result path.
