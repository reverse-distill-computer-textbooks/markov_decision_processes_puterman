# Start here

An MDP turns a repeated choice into a state description, a menu of admissible actions, a transition law and a criterion. Pick the criterion before choosing an algorithm. Terminal reward matters in a finite job, discounting values early return more, and long-run average reward can ignore a costly initial transient.

![A current state and chosen action lead to weighted successor values and an immediate reward.](../assets/bellman.svg)

## Finite horizon lab

The exact finite horizon lab starts from terminal rewards and works backward. At each state and stage, score each action as immediate reward plus the probability-weighted next-stage value. At a tie, either maximizing action is optimal. For the small test models, enumerate complete deterministic Markov policies and compute their values independently by expanding successor paths. This is a reference check, not a scalable planner.

[Python implementation](../labs/finite_mdp.py) · [Rust implementation](../labs/finite_mdp.rs) · [Lab instructions](../labs/README.md)

## Reading path

Read chapters 1–3 for model design. Chapters 4–7 separate finite, discounted and undiscounted total reward. Chapters 8–10 handle long-run averages and their assumptions. Chapter 11 replaces equal decision intervals with action-dependent holding times.

[Publisher edition record](https://onlinelibrary.wiley.com/doi/book/10.1002/9780470316887) · [Printed contents archived by hbz](https://digitale-objekte.hbz-nrw.de/storage2/2016/05/21/file_17/6763772.pdf)
