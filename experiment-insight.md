<div align="center">

# Same understanding. 38% fewer tokens.

### A small experiment found that an AI agent could recover a system's behavior from Sourcebook far more economically than from a conventional codebase.

**One run · Same model · Equivalent programs · Blinded scoring**

</div>

---

## The finding

We gave two fresh AI agents the same questions about two equivalent versions of a software project:

- one expressed with **Sourcebook's prose-first representation**;
- one expressed as a **conventional codebase**.

They achieved exactly the same score—**5 out of 8**—and missed exactly the same three details. But the Sourcebook agent consumed substantially fewer tokens to get there.

| Representation | Understanding-test score | Tokens used | Relative usage |
|---|---:|---:|---|
| **Sourcebook** | **5/8** | **213,077** | `████████████░░░░░░░░` **62%** |
| Conventional | 5/8 | 343,816 | `████████████████████` 100% |

<div align="center">

## **130,739 fewer tokens**

### **38.03% lower token usage at equal measured accuracy**

</div>

This was not a case of trading quality for speed. Neither answer contained a contradiction or an unsupported claim, and blinded evaluators gave both answers the same score.

---

## Why this may matter

AI agents spend a great deal of their context finding, reconstructing, and checking what a system is supposed to do. Sourcebook keeps executable behavior and its human explanation together. The result suggests that this structure may make intent **cheaper for an agent to retrieve**.

That could mean:

- less context consumed before useful work begins;
- lower inference cost for maintenance and onboarding;
- more room in the context window for the actual problem;
- fewer tokens spent reconstructing intent scattered across code and documentation.

This is the most interesting interpretation of the result—not that the Sourcebook agent “understood more,” but that it reached the **same demonstrated understanding with much less computation**.

---

## The wider experiment

The agents also completed three implementation tasks. Every implementation passed its public tests and hidden checks, regardless of representation.

| Across the implementation tasks | Sourcebook | Conventional | Result |
|---|---:|---:|---:|
| Tokens | 2,848,030 | 3,061,059 | **6.96% fewer** |
| Wall time | 929.1s | 991.4s | **6.28% faster** |
| Correct implementations | 3/3 | 3/3 | Tie |
| Blinded quality score | 100/100 | 100/100 | Tie |

Including the understanding test, Sourcebook used **10.10% fewer tokens overall**.

The implementation advantage was not consistent on every individual task. Sourcebook was cheaper on one and more expensive on two. The 38% result on the understanding test is therefore a specific signal about **recovering system knowledge**, not evidence that every operation will always be cheaper.

---

## Discovery, not verdict

This is a large observed effect, but it comes from **one understanding-test run per representation**. It is not yet a population estimate or a statistically established effect.

The next experiment should repeat the comparison across:

1. multiple projects and task families;
2. randomized task and representation order;
3. multiple runs and model families;
4. a harness with enforceable, model-call-level token telemetry.

If the effect survives replication, it would point to a valuable property of prose-first software: not merely that humans can read it, but that machines can recover its meaning with materially less context.

---

<div align="center">

### The hypothesis worth testing

## **When software carries its explanation with it, AI may need less computation to understand it.**

[Read the experiment protocol](short-experiment.md)

</div>
