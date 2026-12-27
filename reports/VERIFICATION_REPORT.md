# Verification report for ledger rows CASES-009 to CASES-012

Version 0.1.2 (Sections 1 to 6 as of version 0.1.0, 2026-12-26; Section 7 added 2026-12-28). Maintainer: Vico Bonfioli (GitHub: ElVec1o). Written with AI assistance (Anthropic's Claude models); the computations were run by AI-written Rust programs and external SAT solvers under the direction of the maintainer. Not peer reviewed.

## 0. Scope and wording

The statements tested here are statements of D. H. Silver (archive concept doi:10.5281/zenodo.25305946, repository silverdavi/lonely-runner, release v4.0.0). The constants, the statements named Units800, Bound1536 and Seven1536, the endpoint bound (19/20)^95 and the composite lifting statement are his.

What this report is: computations we ran on named inputs, under our reading of his statements. What it is not: a check of his manuscript, his proofs, his code, or his certificates, and not a statement about their correctness. Where a computation agrees with a number quoted by the author, the report says so. Where we did not obtain a result, the report says "we could not reproduce" and lists the item as open. We make no ordering or priority statement. The maintainer's computation code is not part of this release (version 0.1.0); the counts are given so that others can compare.

Labels: COMPUTED-exact (integer or rational arithmetic, exhaustive search, or SAT solver verdicts); HEURISTIC (search without completeness); PAPER (hand derivation). Every exhaustive search below was run against controls: brute force on small instances, planted positive instances, a weakened statement that must fail, and kill-and-resume tests.

## 1. Units800 (row CASES-009), COMPUTED-exact

Under our reading (19 positions, one multiple of 160 not divisible by 25, eighteen units modulo 800), an exhaustive hierarchical search from modulus 100 to 800 gives 5,024 supports containing 1 of size at most 18 at modulus 100 (336 after a least-mask reduction), 8,062,974 completed supports at modulus 200, 442,355 at 400, and 0 at 800. These equal the figures in the author's bundle note. Controls: a brute-force count at modulus 200 without the hierarchy agrees (0, 0, 1,722 and 79,272 supports for sizes at most 12, 13, 14, 15); blocking treats distance exactly 1/20 as clear; the weakened statement with 19 units instead of 18 gives 228 blocked supports at modulus 800, so the search does find blocked supports when they exist.

## 2. Endpoint bound (row CASES-010), COMPUTED-exact

Setting: speeds divided by the maximum, squared; each restricted coordinate in a closed interval; h the coordinatewise projection of the constant u onto the intervals. The inequality prod h_i / u < (19/20)^95 was checked by exact big-integer comparison in the three parameter ranges of the author's Proposition 3.3(ii) (rho = 1/20, R = 21/19, s_i = (2 - rho) R^(-i)): range 1 (a < 1361367/32189287), range 2 (rho/s_5 <= a < 1/21, forced times s_0, s_1, s_2, s_5) and range 3 (1/21 <= a < 1/19, forced times s_0, s_1, s_2, (1+rho)R, 1+rho). All three hold strictly. Natural-log margins: -0.0707, -0.0311, -0.0135. With exponent 96 instead of 95 the inequality still holds in range 1 and fails in ranges 2 and 3, so the exponent 95 is tight in this model.

Not reproduced under our reading: the author's bundle speaks of eight exact cases. Our guess of the eight intervals (thresholds rho/s_i, i = 0..6, all times s_0..s_(i-1) used in the interval with lower end rho/s_(i-1)) gives strict inequality in the earlier seven and a violation in the last (ln ratio +0.0183). We take this to mean that our guess of his eight cases differs from his; it says nothing about his statement. We did not see his script, and we did not re-derive the clamping and AM-GM step, only its arithmetic for the three time sets.

## 3. Composite tight lifting, Q in [522, 2080] (row CASES-011), COMPUTED-exact (solver verdicts)

Our own reduction (gcd(Q,20) = 1, Chinese remainder): a lift is blocked on the 20Q grid iff for every (alpha, beta') != (0,0) some position i has || alpha r_i / 20 + beta' tau_i / Q || < 1/20, where r_i in Z/20 is free and primitivity means not all r_i even and not all divisible by 5. This gives one CNF per (tau, Q), decided by kissat in about one to two seconds.

Result: all 1,246 instances (623 values of Q in [522, 2080] coprime to 20, times two tau: [19] and {1..17, 19, 36}) are unsatisfiable. Controls: the reduction against direct blocking on the actual integer tuple (362 of 362 mutations agree, for Q = 521 and 523 and four units); every satisfiable answer in our sweeps decoded to an explicit tuple and re-verified directly; the weakened statement with radius 1/19 is satisfiable in all 94 instances for Q in [523, 639]; a second solver (cadical) on every seventh Q (180 instances) agrees, 180 of 180 unsatisfiable.

Q = 521: for tau = {1..17, 19, 36} the instance is satisfiable, with the explicit tuple v = (9900, 9380, 8860, 8340, 7820, 7300, 6780, 6260, 5740, 5220, 4700, 8869, 3660, 3140, 2620, 2100, 1580, 540, 2120), which blocks all 10,419 grid times k/(20*521) by a direct check, has gcd 1 and reduces modulo 521 to (1..17, 19, 36). For tau = [19] the instance at Q = 521 is unsatisfiable. Whether this is the author's obstruction we cannot say.

Extension (ours): all 1,216 instances for Q in [2081, 3600] are unsatisfiable as well. This is computational evidence for the range the author treats analytically; it is not a proof of that range, and we did not examine his analytic argument.

## 4. Bound1536 and Seven1536 (row CASES-012), partial

Our reading, from the statement as noted by us and not re-checked against the author's text: 19 positions x_i; every grid time t = 1..1535 on the grid of 1536 = 3 * 2^9 is blocked (20 * dist(t x_i, 1536 Z) < 1536); some position divisible by 16; 128 divides Q = prod gcd(x_i, 1536) but 256 does not; no position divisible by 128. Bound1536 has seven valuation profiles for the even positions: [4], [4,1], [4,2], [4,1,1], [5], [5,1], [6]. Seven1536 (additionally exactly one position divisible by 3, and it is divisible by 12) has six: [4,3], [4,2,1], [4,1,1,1], [5,2], [5,1,1], [6,1], giving nine cases with the position divisible by 3.

Reduction (ours, with controls against brute force on grids up to 3 * 2^7): Chinese remainder t = 3u + 512r, folding times by sign, normalising signs, using units of Z/1536 to put an odd position at 1, and lifting level by level through the moduli 2, 4, ..., 512.

4.1 Seven1536 (COMPUTED-exact, second implementation). In all nine cases the exhaustive level-by-level lift finds no counterexample (0 leaves, 0 verification failures, 0 states at modulus 256). The largest case, profile [6,1], took 1.05 CPU-hours and 32,895 shards; canonical state counts at the three heaviest levels were 1,506,892,882, 339,938,214 and 0. The second implementation was written from the written reduction and agrees with the earlier one on every per-level state count for all nine cases (34 further instances against the earlier program, identical leaf counts and per-level vectors). Controls: 382 raw brute-force instances (166 positive, 216 negative), 30 planted obstructions found, positive controls at full size (28 and 26 odd positions give blocked lists), a kill and resume test that is byte-identical, weakening ladders (one to three extra positions, or radius 1/19 to 1/16, still give no counterexample at full size). We did not compare with the author's counts (4,207 dyadic lists), which count a different object.

4.2 Bound1536, region 'dyadic cover of the 511 dyadic times by at most 17 assigned positions' (COMPUTED-exact). For profiles [4], [5] there is no such cover with at most 17 positions; for [6] none with at most 18 (all gap cases of the search finished). For [5,1]: all 127 gap cases finished, 7,996,487,971 nodes, 0 covers; a run on GitHub Actions reproduced all 127 local lines. For [4,2]: all 127 gap cases finished locally, 15,746,006,619 nodes, 0 covers; the GitHub Actions run covers gap cases 1 to 76 only (15,744,799,223 nodes) and its 76 lines equal the local ones. Meaning: one mechanism for a counterexample (a dyadic cover by positions divisible by 3 plus two further free positions) is excluded in these profiles, and so is every counterexample with exactly two positions not divisible by 3 in profiles [4], [5], [6]. This does not establish Bound1536 for any profile.

## 5. What is open (not done, and not claimed)

* Bound1536 profiles [4,1] and [4,1,1] in the region above: not run (estimated 4.4e10 and 1.5e11 nodes).
* The region of covers using all 19 positions: not enumerated for any profile; for profile [6] only gap cases g = 8..11 were run (no cover). A heuristic sample of 40 covers with exactly 19 positions for [6] was decided exactly by SAT for the residues modulo 3 (the all-zero assignment is the only one in every case); this is a sample, not a proof.
* Counterexamples with three or more positions not divisible by 3 in profiles other than [4], [5], [6].
* Gap cases g = 77..127 of [4,2] on GitHub Actions (done locally only).
* A further GitHub Actions rerun of the open items is in progress at the time of writing. Nothing from it is claimed here.
* The author's own numbers (70,163 dyadic lists and 4,207 for T = 7) and his code and certificates: not compared, not run.
* Heuristic annealing at all thirteen profiles found no blocked list that contradicts either statement; absence of a find proves nothing.

## 6. Limits

The reductions are ours and rest on our reading of the statements; if the author's statements differ from our reading, our results concern our reading. All integer computations are exact; the results for sections 4.1 and 4.2 are outputs of exhaustive searches whose correctness rests on the controls listed, not on a formal proof. No Lean was used for any computation in this report.

## 7. Update of 2026-12-28 (version 0.1.2): rows CASES-012 items closed under our reading

Same conventions as Section 0: computations on named inputs under our reading of statements of D. H. Silver; nothing here concerns the correctness of his manuscript, proofs, code or certificates. The searches are the exhaustive dyadic-cover search of Section 4.2 run on GitHub Actions (one gap case per shard, g = 1 to 127, controls job green in every run), with engine commit 529792e.

| profile | positions | gap cases | nodes | covers | CI run |
|---|---|---|---|---|---|
| [4,1] | at most 17 | 127 of 127 | 43,931,992,100 | 0 | 51935624696 |
| [4,1,1] | at most 17 | 127 of 127 | 146,783,306,766 | 0 | 51935649661 |
| [6] | at most 19 | 127 of 127 | 84,741,055,821 | 62, in 12 gap cases | 51935637373 |

The 62 covers of profile [6] (g = 13: 4, 15: 2, 16: 4, 17: 6, 19: 18, 20: 4, 21: 8, 22: 6, 25: 4, 27: 2, 29: 2, 37: 2) were each passed through the second phase (residues modulo 3 of the 19 positions) using a leaf dump (CI run 52000783222 for the 60 leaves of the other gap cases, with gap 19 split into 16 sub-shards; a local run for the 2 leaves of g = 37). In all 62 cases the second phase finds no assignment that blocks all times. Node counts and cover counts of the dump runs equal those of the runs above. Under our reading the region (gap-canonical form, modulus 2^9, threshold 1/20, the pruning of the engine) therefore contains no blocked configuration for profile [6] at 19 positions, and none for [4,1] and [4,1,1] at 17 positions.

Differences and caveats. (i) Older local counts for profile [6] at 19 positions, gap cases g = 8 to 11, were 6,017,671; 551,615,623; 3,905,807,139; 7,782,547,575 nodes, against 6,017,663; 551,615,277; 3,905,805,993; 7,782,540,049 in the CI runs and in the current build (0 covers in both); the old runs used an earlier build of the same program, and we did not identify which change caused the difference. (ii) An earlier internal note described two covers of g = 37 as having zero nonzero residues; the leaf dump shows they are killed by the second phase, as stated above. (iii) Still open: the 19-position region for profiles other than [6]; counterexamples with three or more positions not divisible by 3 in profiles other than [4], [5], [6]; the CI rerun of profile [4,2] for gap cases 77 to 127. This section does not establish Bound1536 for any profile.
