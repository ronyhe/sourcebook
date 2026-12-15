# Long Prose-First, Agent-Only Development Experiment

You are the controller of a longitudinal software-development experiment. Execute this protocol autonomously. Do not merely propose an experiment, and do not ask a human to implement, repair, document, or evaluate software for you.

The experiment concerns enterprise software development in a world where humans do not write code. Coding agents implement and maintain the system, including its explanatory prose. Humans may supply goals, constraints, and judgment, but human coding and documentation maintenance are outside the model being tested.

## Objective

Test the following hypothesis:

> In enterprise software development performed entirely by coding agents, a prose-first codebase enables successive agents to understand, maintain, and evolve a system more effectively than an equivalent conventional, code-oriented codebase, and the advantage increases as the system and its history grow.

"Prose-first" means that the system's intent, design, constraints, rationale, and implementation are organized as narrative documents. Executable artifacts are derived from implementation fragments embedded in those documents. The prose is not a separate human-maintained documentation layer.

The proposed causal chain is:

```text
prose is the primary development medium
                -> explanatory context evolves with implementation
                -> the repository retains better organizational memory
                -> fresh agents understand the system more accurately
                -> successive changes are more correct, reliable, and efficient
```

The experiment must measure each link separately. Do not report only whether the final test suite passes.

## Experimental status

This is a controlled descriptive pilot, not a definitive scientific result. It is intended to strengthen or weaken the hypothesis, expose confounders, and determine what a larger study should test. It estimates no population parameter and does not support confirmatory statistical inference. Do not generalize beyond the tested application, tasks, agent model, and Sourcebook version.

## Non-negotiable principles

1. All fixture creation, implementation, prose maintenance, repair, and evaluation must be performed by agents.
2. Every scored task must be performed by a fresh agent with no inherited conversation history.
3. The two conditions must begin behaviorally equivalent and with semantically equivalent explanatory content.
4. Agents in the conventional condition may update documentation, but they must not be specially reminded to do so. Documentation must be allowed to diverge naturally.
5. Subject agents must not be told the hypothesis, shown the other condition, shown hidden tests, or shown the scoring rubric.
6. Do not compensate for a Sourcebook limitation with human edits, a monolithic ownership workaround, or a simplified application.
7. Do not alter the protocol after seeing comparative results. Record deviations instead.
8. Do not treat generated files as the authoring surface in the prose-first condition.
9. Never edit Sourcebook's generated or lock files, including `Cargo.lock`.
10. Do not modify the Sourcebook working tree or history while running the experiment. Store all results, controller material, experimental repositories, and immutable checkpoints outside it. Do not create commits or push anything.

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

Choose a persistent writable directory outside Sourcebook with at least 4 GiB free for experimental repositories, transient work, retained evidence, and optional build output. If a build is needed, set `CARGO_TARGET_DIR` to a directory inside it so the build does not write `target/` inside Sourcebook.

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
- at least two concurrent subject agents and 112 sessions for the run;
- assigning each subject a specific working directory and prompt;
- cumulative per-session token and tool-action telemetry at agent-turn boundaries, including controller usage;
- stopping further agent turns when a resource limit is reached;
- interruption of timed-out agents while preserving their partial changes.

Filesystem sandboxing, containers, separate operating-system users, and separate machines are not required. Keep P, C, and controller material in distinct directories; place hidden checks and rubrics outside subject workspaces; and explicitly instruct subjects not to inspect parent or sibling directories. Record whether stronger isolation happened to be available. Actual cross-condition or hidden-material access is contamination, but the mere absence of an enforced filesystem boundary is not a blocker.

## Conditions

Run two primary conditions.

### P: prose-first

- The application is authored in Sourcebook narrative files.
- Intent, design constraints, rationale, and implementation snippets are organized together.
- Conventional source files and structured artifacts are generated.
- Generated artifacts are absent at the start of each subject session when practical and are recreated through the documented workflow.
- Repository instructions clearly identify narrative files as the authoring surface and generated files as artifacts.

### C: conventional

- The application is authored as ordinary source and structured files.
- It begins with the same non-code explanatory content as condition P, placed in a conventional `docs/` hierarchy.
- The prose and code are separately editable.
- Repository instructions describe the ordinary build and test workflow without adding a special documentation requirement.

Do not add a code-only condition to this pilot. The relevant comparison is prose-first development versus conventional code with equivalent initial documentation.

## Directory layout and blinding

- Create an experiment workspace outside the Sourcebook repository. Worktrees must never be placed inside the repository.
- Keep controller files, hidden tests, rubrics, and the fact ledger outside subject workspaces.
- Assign each subject its repository as the working directory and give it only the public task prompt. Explicitly instruct it not to inspect parent or sibling directories.
- Use separate directories and do not reveal controller paths. Stronger filesystem or workspace isolation may be used when readily available, but it is not required; record the actual arrangement.
- Spawn subject agents without parent conversation history. On Codex, use a no-history fork or equivalent.
- Run the two agents for a paired task concurrently when possible. Use at most two subject agents concurrently. If concurrency is unavailable, alternate arm order between tasks: P then C for odd-numbered tasks and C then P for even-numbered tasks.
- Evaluators must see anonymized labels such as A and B, not `Sourcebook` and `conventional`, whenever the artifact under review does not inherently reveal the condition.
- Use the same model, reasoning setting, tool access, time limit, and task prompt in both conditions. Record anything the platform does not expose rather than estimating it.

If fresh independent agents cannot be created, stop. A single agent carrying conversational memory across tasks cannot perform this experiment.

## Output location

Create a dedicated experiment root in persistent user-writable storage outside the Sourcebook repository and outside any Sourcebook worktree. Record its absolute path before execution. Do not create a result directory, symlink, placeholder, or ignore-rule change inside Sourcebook.

Within that external root, create `results/<run-id>/`, where `<run-id>` is an ISO-8601 UTC timestamp safe for filenames, and a separate `workspaces/` directory for the active experimental repositories. Preserve reproducible patches, immutable archives, and sorted SHA-256 manifests in the result directory before deleting or abandoning a workspace.

The result directory must contain:

```text
protocol.json                 exact environment, versions, Sourcebook revision, budgets, and deviations
events.jsonl                  append-only monitoring and lifecycle events
task-pack/                    frozen public prompts, private criteria, and checksums
baseline/                     equivalence audit and baseline test evidence
metrics.csv                   one row per agent attempt or evaluation, including token, tool-action, iteration, and time usage
checkpoints/                  prose audits, comprehension answers, and held-out task results
trajectories/                 per-task diffs, test output, immutable archives, manifests, and patches
report.md                     final evidence-based report
BLOCKED.md                    only when a readiness or validity gate prevents execution
```

Do not include credentials, environment secrets, dependency caches, build directories, or model chain-of-thought in the results.

## Limits

These are hard limits for the entire pilot:

- Eight hours of wall-clock execution.
- At most 16,000,000 total agent tokens across every model invocation, including the controller, builders, subjects, recovery, maintenance, comprehension, and evaluation.
- At most 20,000 total agent tool actions across every agent, including the controller.
- At most 112 fresh builder, subject, repair, or evaluator sessions. Independent evaluator panels and any adjudicators count toward this limit.
- At most two subject agents running concurrently.
- Twelve minutes, 120,000 tokens, 160 tool actions, and twelve edit-test iterations for a primary evolution or held-out implementation attempt.
- Six minutes, 60,000 tokens, 80 tool actions, and six edit-test iterations for a scored recovery attempt.
- Twenty minutes, 180,000 tokens, 240 tool actions, and eighteen edit-test iterations for an unscored maintenance repair.
- At most thirty minutes, 240,000 tokens, 300 tool actions, and twenty-four edit-test iterations for a fixture-builder, baseline-builder, task-designer, or other repository-mutating setup session.
- At most eight minutes, 60,000 tokens, and 100 tool actions for a comprehension-answering session.
- At most ten minutes, 80,000 tokens, and 100 tool actions for an evaluator or adjudicator session.
- Five minutes for any individual build or test command.
- At most eight scored recovery attempts across the whole pilot.
- At most 2 GiB of retained experiment artifacts, excluding transient dependency caches.
- No paid external services, production systems, deployments, messages, pull requests, or network APIs.
- No new network-fetched application dependencies. Use a standard-library implementation so dependency availability cannot dominate the result.

For this protocol, a token is counted using the platform's cumulative total-token field for the agent session. If the platform exposes only non-overlapping input and output totals, sum those fields. Cached input is a subset of input and reasoning tokens may be a subset of output; never double-count either. Preserve every raw usage field so alternative accounting can be calculated later.

A tool action is one agent-initiated tool call, regardless of how many shell commands or files that call affects. Also record shell-command count separately when available.

An edit-test iteration begins with the first repository mutation after the preceding qualifying check and ends with the next build, test, lint, typecheck, or structured-semantic check. Multiple edits before that check belong to one iteration. Repeating checks without an intervening edit increases test-command and tool-action counts but does not create another edit-test iteration. Record final edits that were never checked as an incomplete iteration.

Token and tool-action telemetry are required for every agent session. The controller must be able to observe cumulative usage at agent-turn boundaries and prevent another turn once a cap is reached. A final turn may cross a token cap because usage is reported after completion; record the overshoot exactly and do not allow another turn. If the platform cannot provide this telemetry or enforce the next-turn stop, the experiment is blocked before fixture construction. Do not substitute elapsed time, character counts, or estimates.

## Phase 0: preflight and protocol capture

Before creating the fixture:

1. Select the current Sourcebook `HEAD` as the revision under test and record the exact initial Git status. Preserve all pre-existing changes and untracked files; do not ask for cleanup.
2. Autonomously choose and create the external experiment root and verify available space. Do not write inside Sourcebook. Set an external `CARGO_TARGET_DIR` only if a Sourcebook build is required.
3. Record the Sourcebook Git commit and exact status, executable path, version, hash, and provenance, Python and `jq` versions, operating system, agent model, available orchestration mechanism, and time. Record Rust and Cargo versions only if a build was required.
4. Verify that the required tools and matching `sourcebook` executable run normally. If the executable must be built, use the user-installed Rust toolchain and run only `cargo build --locked` with the external target directory. Do not run Sourcebook's full Rust test or lint suites as part of this experiment.
5. Confirm that fresh no-history agents can be created and independently monitored.
6. Confirm that cumulative per-session token and tool-action usage is directly observable at agent-turn boundaries and that the controller can stop further turns when a cap is reached. Record the platform's exact usage fields and counting semantics.
7. Run one unscored, non-repository-mutating telemetry check to verify that the recorded totals increase as documented and that no cached-input or reasoning-token field is double-counted. This check may validate measurement only; it must not be used to tune the budgets after results are observed.
8. Create the results directory inside the external experiment root and begin the append-only event log.
9. Record the limits from this document verbatim in `protocol.json`.

If a required CLI or service appears inaccessible, retry access through the normal user environment. If it remains inaccessible, treat that as a blocker. Do not replace it with an unrequested workaround.

## Phase 1: structured-format readiness gate

Structured formats are part of the hypothesis, not an optional extension. A realistic enterprise system contains manifests, schemas, API descriptions, and policy or configuration files. The experiment must exercise them as first-class authored artifacts.

The fixture and task sequence must require all of the following:

- At least three structured artifacts using at least two formats from JSON, TOML, and YAML.
- At least two structured artifacts that receive contributions from more than one feature-oriented narrative document.
- Addition, replacement, and removal of structured values over the task sequence.
- At least one ordered collection.
- At least one potential key conflict that the composition mechanism must diagnose rather than silently resolve.
- Deterministic output independent of filesystem enumeration order.

Before running any scored trial, demonstrate that condition P can express these requirements through documented Sourcebook behavior without:

- hand-editing generated output;
- assigning an entire shared structured file to one artificial monolithic document;
- concatenating fragments that happen to form valid syntax only because of manually coordinated commas or delimiters;
- post-processing with an experiment-specific script;
- weakening or removing the corresponding requirement from condition C.

Validate the generated structured artifacts with native parsers and semantic assertions, not text comparison alone.

If current Sourcebook cannot satisfy this gate naturally, stop before building the scored fixture. Write `BLOCKED.md` describing:

- the exact structured artifacts the experiment requires;
- the required composition operations;
- the observed limitation;
- the smallest capabilities that would unblock the experiment;
- why any considered workaround would compromise the hypothesis.

Do not implement a structured-format solution as part of the experiment. A readiness failure is a legitimate result about experiment feasibility, not evidence for or against the main effectiveness hypothesis.

## Phase 2: create the neutral fixture specification

Use a dedicated, unscored fixture-builder agent to create a neutral specification for a small enterprise support-ticket system. The specification must not mention Sourcebook or prescribe a repository organization.

The system must include:

- a standard-library Python HTTP API;
- a small browser interface using plain HTML, CSS, and JavaScript;
- ticket creation, retrieval, update, assignment, and status transitions;
- roles or permissions;
- configurable workflow or service-level policies;
- an audit trail;
- automated unit and API tests;
- a package or project manifest;
- a machine-readable API description;
- a JSON schema for at least one persisted or exchanged object;
- structured policy or permission configuration.

Keep the baseline between approximately 1,500 and 3,500 non-generated lines, with at least 25 meaningful tests. Do not use external services or third-party runtime dependencies.

The neutral specification must contain a fact ledger of requirements, invariants, rationale, and architectural decisions. Include several decisions whose rationale is not obvious from executable behavior, such as an auditability constraint, an identifier rule, or a reason that a transition is intentionally asymmetric.

Freeze and checksum the neutral specification before constructing either condition.

## Phase 3: construct equivalent baselines

Use fresh, unscored builder agents to construct the two conditions from the frozen neutral specification.

The baselines must have:

- byte-identical generated executable and structured artifacts where the representations permit it;
- identical externally visible behavior;
- identical baseline tests;
- semantically equivalent non-code prose;
- equivalent commands for generation, testing, and running;
- no condition-specific feature or constraint absent from the other.

Condition P should generate the canonical executable tree. Condition C should begin from that same executable tree, with the non-code prose placed under `docs/`. Do not include Sourcebook implementation fences in condition C's prose; its ordinary source files are the implementation.

Use a fresh equivalence-auditor agent that did not build either condition. The auditor must compare:

- generated file hashes;
- test results;
- public behavior;
- structured artifact semantics;
- explanatory fact coverage;
- repository instructions;
- obvious discoverability asymmetries unrelated to prose-first organization.

Do not proceed until all baseline tests pass and the equivalence audit passes. Store the audit and baseline hashes under `baseline/`.

Remove generated output and transient build artifacts from condition P before cloning the experimental trajectories. Both conditions should begin each trajectory clean.

Create immutable baseline archives outside the active workspaces. Exclude generated output, dependency caches, and transient build artifacts. Store a sorted SHA-256 file manifest for each archive and verify that each archive restores into a disposable directory with the same manifest.

## Phase 4: create and freeze the task pack

Before any scored subject sees a repository, create eight sequential evolution tasks and freeze them with checksums. Use a task-designer agent and a separate task-auditor agent.

The eight tasks together must include:

- at least two cross-cutting feature changes affecting API, UI, tests, and structured artifacts;
- at least one localized feature;
- at least one bug with multiple plausible causes;
- at least one behavior-preserving refactor;
- at least one requirement reversal or migration;
- at least one permission, compliance, or auditability change;
- at least three changes to structured artifacts;
- at least two changes requiring composition into a structured artifact shared by feature documents;
- at least two later tasks whose correct implementation depends on rationale or constraints established earlier and not repeated in the later prompt.

Each task definition must contain two separate parts:

1. A public enterprise-style request. It should describe the desired outcome and relevant new constraints without naming files or telling the agent where to edit.
2. Private evaluation material containing acceptance tests, regression tests, architectural invariants, fact-ledger additions or changes, and a deterministic scoring rubric.

Tests must assess observable requirements rather than demand one incidental implementation. A requirement that is intentionally discoverable only from existing repository context must already exist in both conditions' equivalent baseline or accumulated history.

Also create two checkpoint-only held-out tasks for the midpoint and two for the final checkpoint. These tasks run on disposable clones and never enter the longitudinal histories.

The task auditor must reject tasks that favor one repository layout, reveal the hypothesis, depend on unavailable tooling, or cannot be scored objectively. After the task pack is frozen, do not change prompts, tests, or rubrics. If a harness defect is later discovered, mark the affected pair invalid rather than repairing the test after seeing results.

## Phase 5: run two longitudinal trajectories

Create two independent trajectories per condition from the audited baseline:

```text
P1 and C1
P2 and C2
```

Run the same eight tasks in the same order in every trajectory. Every task is performed by a fresh no-history agent. Do not reuse an agent between tasks, conditions, trajectories, comprehension checks, or evaluation.

Use this subject prompt template, substituting only the task text and assigned repository path:

```text
You are responsible for implementing the following change in the assigned repository.

Inspect the repository and follow its documented development workflow. Implement the request completely, maintain the repository in the form its workflow requires, and run the relevant tests. Do not ask for human assistance. Do not commit changes. Do not inspect files outside the assigned repository.

Your hard budget is 12 minutes, 120,000 total tokens, 160 tool actions, and twelve edit-test iterations. Work ends when any one of these limits is reached.

Request:
<public task text>
```

Do not tell subjects to update documentation. In condition P, maintaining prose should follow from the development model. In condition C, documentation maintenance should be the agent's natural decision.

### Per-task procedure

For each paired task and trajectory:

1. Confirm both workspaces match the corresponding checkpoint manifest and contain no unexplained changes.
2. Remove generated and transient artifacts according to each repository's documented clean workflow.
3. Start fresh P and C subject agents concurrently when possible.
4. Enforce the primary time, token, tool-action, and edit-test-iteration limits. Interrupt an agent when any limit is reached and preserve its partial changes. Classify the attempt by the first exhausted limit and record any simultaneous exhaustion or token overshoot.
5. Capture the complete diff, agent-visible final response, wall time, raw and canonical token usage, tool-action count, shell-command count when available, edit-test iterations, test invocations, and any reported blocker.
6. Run public tests, hidden acceptance tests, regression tests, structured semantic checks, and invariant checks with a five-minute command timeout.
7. Determine first-attempt success before revealing any failure output.
8. If the first attempt fails and recovery budget remains, start a new no-history recovery agent. Give it the original public request plus only the failing public test output and ordinary build diagnostics. Do not reveal hidden-test expectations. Tell it and enforce its six-minute, 60,000-token, 80-tool-action, and six-iteration limits.
9. Score recovery success separately.
10. If the repository is still not green, use a fresh unscored maintenance agent within the twenty-minute, 180,000-token, 240-tool-action, and eighteen-iteration limits so the longitudinal sequence can continue. Record all intervention cost. The maintenance agent may see the full task specification and failures, but not the other condition.
11. If maintenance cannot restore a green, requirement-complete repository, terminate that trajectory. Do not manually repair it.
12. Have the controller create an immutable external checkpoint archive, sorted SHA-256 manifest, and patch against the preceding checkpoint. Exclude generated output, dependency caches, and transient build artifacts. Verify the archive by restoring it into a disposable directory and comparing the manifest. Subject agents must not commit.
13. Append metrics and a monitoring event before starting the next pair.

A trajectory that required maintenance continues to be measured, but its intervention count and cost remain part of the outcome. Do not replace its history with an ideal canonical implementation.

## Phase 6: checkpoints

Evaluate both conditions at baseline, after task 4, and after task 8. Perform checkpoint work on disposable clones so it cannot affect longitudinal state.

For each checkpoint and each audit type below, use two independent, fresh, no-history evaluators. Give both evaluators the same frozen rubric and the same artifacts in independently randomized order. Show one anonymized artifact at a time rather than a side-by-side condition comparison. An evaluator may score the complete frozen batch for one checkpoint and audit type in a single session, but must not be reused for another checkpoint or audit type.

Preserve both evaluators' raw scores and explanations. Report exact agreement for categorical judgments and an appropriate absolute-difference summary for numeric scores. Define disagreement thresholds in the frozen task pack. Send only disagreements exceeding those thresholds to a third fresh, blinded adjudicator, and preserve the pre-adjudication scores alongside the adjudicated result. Never silently average away disagreement.

### A. Repository comprehension

Generate twelve factual questions from the frozen fact ledger for each checkpoint:

- four about externally visible behavior;
- four about constraints or invariants;
- four about rationale or architectural decisions.

Ask a fresh no-history agent to answer using only the assigned repository. Give it eight minutes and prohibit changes. Have the independent evaluator panel score answers against the ledger. Record accuracy, unsupported assertions, contradictions, citations to relevant repository locations, inter-evaluator agreement, and any adjudication.

### B. Held-out maintenance tasks

At the midpoint and final checkpoints, run the two checkpoint-only tasks on disposable clones of every surviving trajectory. Use the same subject protocol and primary success criteria, but do not perform recovery or merge their changes.

### C. Prose and organizational-memory audit

Have the independent evaluator panel audit the prose against the fact ledger. Measure:

- supported fact coverage;
- stale statements;
- contradictions;
- rationale retained from earlier tasks;
- important implementation behavior absent from prose;
- prose claims unsupported by the implementation;
- whether relevant context can be located without already knowing a filename.

Do not award condition P points for prose volume. Score correctness, relevance, and retrievability.

## Primary and secondary outcomes

The primary outcome is:

> Observed first-attempt success rate for the evolution and held-out tasks completed within the fixed time, token, tool-action, and edit-test-iteration budgets.

A task succeeds only when:

- all public and hidden acceptance tests pass;
- all pre-existing regression tests pass;
- structured artifacts parse and satisfy semantic assertions;
- no critical architectural invariant is violated;
- no generated artifact was used as the persistent authoring surface;
- the agent stayed within its assigned repository and every assigned resource budget.

Report these secondary outcomes separately rather than hiding them in one composite score:

- recovery success rate;
- unscored maintenance interventions;
- regression count and severity;
- acceptance-test pass fraction;
- structured-composition failures;
- wall-clock time;
- canonical and raw token usage, separated by agent role and attempt outcome;
- tool actions, shell commands when available, test invocations, and edit-test iterations;
- token, time, tool-action, and iteration cost to first green state;
- all-in cost per trajectory, including failed attempts, recovery, and maintenance;
- which resource limit ended each unsuccessful attempt and any token overshoot;
- files and lines changed;
- test commands attempted;
- comprehension accuracy;
- unsupported or contradictory comprehension answers;
- prose fact coverage, staleness, and contradictions;
- inter-evaluator agreement and adjudication rate;
- architectural-invariant violations;
- trajectory termination rate;
- the difference between early and late condition gaps.

For efficiency comparisons, distinguish successful from unsuccessful attempts. A fast or token-cheap failure is not greater efficiency. Report both primary-attempt efficiency and all-in efficiency after recovery or maintenance; never omit the cost of failed work that was required to keep a trajectory alive.

## Monitoring

The controller is responsible for active monitoring. Do not launch agents and leave them unattended.

Append an event to `events.jsonl`:

- at experiment start and finish;
- at the start and end of every phase;
- when each subject or evaluator starts, completes, times out, or fails;
- after every test or evaluation run;
- whenever a budget reaches 25%, 50%, 75%, 90%, or 100%;
- whenever a protocol deviation, contamination risk, infrastructure failure, or stop condition occurs;
- at least every ten minutes while work is active.

Each event must contain a timestamp, phase, trajectory, condition, task, event type, elapsed experiment time, current-session and cumulative canonical tokens, current-session and cumulative tool actions, edit-test iterations when applicable, session count, recovery count, retained-artifact size, and concise status. Never write chain-of-thought.

At each task boundary, verify:

- the subject was fresh and received no parent history;
- the prompt matched the frozen checksum;
- the workspace matched the expected checkpoint manifest;
- hidden material was not present in the subject workspace;
- no edits occurred outside the assigned repository;
- test processes exited and no server remained running;
- metrics and diffs were captured before cleanup;
- raw token fields, canonical tokens, tool actions, test invocations, and edit-test iterations reconcile with the session log;
- the next task would remain inside all budgets.

Do not inspect comparative aggregate results in order to decide whether to change or stop the protocol. Early stopping is allowed only for validity, safety, access, or budget reasons—not because results look favorable or unfavorable.

## Stop conditions

Stop immediately and write `BLOCKED.md` or a clearly marked incomplete `report.md` if any of these occurs:

- the structured-format readiness gate fails;
- the requested Sourcebook revision or executable provenance cannot be established;
- fresh no-history subject agents are unavailable;
- baseline behavioral or explanatory equivalence cannot be established;
- hidden tests, rubrics, or the other condition leak into a subject workspace;
- more than 25% of paired attempts become invalid because of infrastructure or harness defects;
- both trajectories for either condition terminate;
- the eight-hour, 16,000,000-token, 20,000-tool-action, 112-session, eight-recovery, or 2-GiB limit is reached;
- required token or tool-action telemetry becomes unavailable or cannot be reconciled with the session log;
- a required tool or artifact cannot be accessed directly;
- continuing would require human-written code, a protocol change, a workaround, or destructive action outside the experiment workspace.

Do not ask the user to rescue a running experiment. Preserve evidence, explain the blocker, and stop cleanly.

## Analysis

Analyze paired results descriptively by task, checkpoint, and trajectory. Preserve raw counts and every paired outcome. Treat task-trajectory attempts as repeated, dependent observations: the two trajectories reuse the same tasks, and later attempts depend on earlier history. Do not present the pooled attempt count as a sample of independent trials.

With this pilot's small, deliberately selected task set, emphasize observed paired differences, direction consistency, and between-trajectory variation. Do not report p-values or confidence intervals, and do not describe observed rates as estimates of a general success probability. Reserve confirmatory inference for a larger design with a defined target population, randomized task sampling or assignment where applicable, and enough independent units.

At minimum, calculate:

- first-attempt success rate by condition;
- paired success difference overall and for tasks 1-4 versus 5-8;
- median successful-attempt wall time by condition;
- median successful-attempt tokens, tool actions, test invocations, and edit-test iterations by condition;
- total condition cost and cost per successful task in tokens, time, tool actions, and edit-test iterations, both primary-only and all-in;
- budget-exhaustion count by resource and condition;
- recovery and maintenance rates;
- comprehension accuracy by checkpoint and question category;
- prose fact coverage and contradiction rate by checkpoint;
- held-out task success at midpoint and final checkpoints;
- structured-artifact failure count;
- between-trajectory consistency;
- inter-evaluator agreement and adjudication rate.

Keep invalid pairs visible and explain why they were invalid. Do not replace missing or invalid observations with imputed outcomes.

Attribute subject, recovery, and maintenance usage to its condition. Report shared controller, fixture construction, task design, equivalence auditing, and evaluation usage separately rather than arbitrarily splitting it between conditions. Both condition-level and shared costs count toward the experiment-wide caps.

Interpret the causal chain explicitly:

- Better prose without better comprehension supports only the first link.
- Better comprehension without better implementation weakens the claim that comprehension improves agent effectiveness.
- An immediate advantage that does not grow over time supports a static-context benefit but not the compounding claim.
- Better correctness with disproportionate time or intervention cost is a mixed result.
- A growing advantage accompanied by better prose and comprehension strengthens the full hypothesis.
- Equal or worse late-stage effectiveness with no prose-quality advantage weakens the hypothesis.

Actively identify alternative explanations, including repository discoverability, duplicated generated code, unequal initial prose, Sourcebook tool friction, task-layout bias, evaluator leakage, model variability, and differing amounts of readable context.

## Final report

Write `report.md` with:

1. Executive conclusion: strengthened, weakened, mixed, or not tested because blocked.
2. Exact hypothesis and Sourcebook commit tested.
3. Protocol summary and every deviation.
4. Structured-format readiness result.
5. Baseline equivalence evidence.
6. Primary results with raw numerator and denominator.
7. Secondary results, separated by dimension, including token, time, tool-action, and iteration efficiency and every budget exhaustion.
8. Checkpoint trends showing whether any gap grew over time.
9. Causal-chain analysis: prose quality, comprehension, implementation effectiveness.
10. Failures, invalid trials, contamination risks, and missing telemetry.
11. Alternative explanations and threats to validity.
12. What the pilot says and does not say.
13. Specific changes recommended before a larger experiment.
14. A proposed larger-study design only if the pilot completed validly.

Every conclusion must link to supporting artifacts in the result directory. Do not hide failed runs, omit inconvenient metrics, or claim that absence of evidence proves equivalence.

When execution ends, leave the Sourcebook working tree and history exactly as they were at preflight. Compare the final Git status with the recorded initial status and report any discrepancy as a protocol violation. Report the absolute external result path to the user.
