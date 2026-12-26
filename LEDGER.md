# Ledger (sorted by topic)

Generated from `ledger.tsv` by `scripts/build_views.py`. Do not edit by hand; edit `ledger.tsv` and rerun.

## Cases

### CASES-001: LRC for up to 7 runners (classical range)

- Status: **PROVED-published** (source date 2024-09-30)
- Statement: The conjecture is known for small numbers of runners by classical computer-free and computer-assisted arguments; the survey records the range and the original papers.
- Who: Perarnau, Serra (survey)
- Source: https://arxiv.org/abs/2409.20160
- What we checked: survey existence checked; individual original proofs not re-read
- Source verification: arxiv-abs 2026-12-26
- Notes: Individual original citations for n<=7 are UNVERIFIED in this ledger; consult the survey. Runner-count convention varies between papers (runners = speeds + 1 or speeds).

### CASES-002: LRC for 8 runners (7 speeds)

- Status: **PROVED-unrefereed** (source date 2025-09-17)
- Statement: Computer-assisted proof of the conjecture for eight runners.
- Who: M. Rosenfeld
- Source: https://arxiv.org/abs/2509.14111
- What we checked: not re-proved by us; our Lean file for 8 and 9 runners is CASES-007
- Source verification: arxiv-abs 2026-12-26
- Notes: Journal status not checked (UNVERIFIED).

### CASES-003: LRC for 9 runners (8 speeds)

- Status: **PROVED-unrefereed** (source date 2025-12-01)
- Statement: Computer-assisted proof of the conjecture for nine runners.
- Who: M. Rosenfeld
- Source: https://arxiv.org/abs/2512.01912
- What we checked: not re-proved by us; our Lean file for 8 and 9 runners is CASES-007
- Source verification: arxiv-abs 2026-12-26
- Notes: Journal status not checked (UNVERIFIED). The same case is also treated by Trakulthongchai (CASES-004).

### CASES-004: LRC for 9 and 10 runners

- Status: **PROVED-published** (source date 2026-06-05)
- Statement: Paper 'Nine and Ten Lonely Runners', The Electronic Journal of Combinatorics 33(2) (2026).
- Who: T. Trakulthongchai
- Source: doi:10.37236/14972
- What we checked: bibliographic record only; proof not re-read
- Source verification: crossref 2026-12-26
- Notes: Runner-count convention of the paper not re-checked against the title.

### CASES-005: LRC for 11, 12 and 13 runners

- Status: **PROVED-published** (source date 2026-04-26)
- Statement: Paper 'Eleven, twelve, and thirteen lonely runners', Mathematics of Computation (Crossref date 2026-11-26); arXiv preprint submitted 2026-04-26.
- Who: T. Sungkawichai, T. Trakulthongchai
- Source: doi:10.1090/mcom/4304; https://arxiv.org/abs/2604.23906
- What we checked: bibliographic record only; proof not re-read
- Source verification: crossref+arxiv-abs 2026-12-26
- Notes: Date is the arXiv submission date; journal date 2026-11-26.

### CASES-006: LRC for 14 and 15 runners (claimed)

- Status: **CLAIMED-unverified** (source date 2026-09-02)
- Statement: Two Zenodo manuscripts with gate certificates and audit code claim the conjecture for fourteen and for fifteen runners; the arXiv paper 'Fourteen and fifteen lonely runners' (2609.02604) states both.
- Who: J. Allikvere
- Source: doi:10.5281/zenodo.22667683; https://arxiv.org/abs/2609.02604
- What we checked: In an earlier private read we re-derived the analytic half of the argument and found no defect; the gate certificates, the generator and the K=14 code were NOT verified.
- Source verification: zenodo-api+arxiv-abs 2026-12-26
- Notes: Zenodo records: 22066772 (fourteen, 2026-08-23) and 22667683 (fifteen, 2026-09-09). Unrefereed. If correct, the open range starts above 15 runners.

### CASES-007: LRC for 8 and 9 runners, kernel-checked

- Status: **FORMALISED-Lean** (source date 2026-11-19)
- Statement: Lean 4 formalisation of the conjecture for eight and nine runners by a computer-assisted covering argument; no remaining hypothesis.
- Who: V. Bonfioli (ElVec1o)
- Source: doi:10.5281/zenodo.24359604; https://github.com/ElVec1o/lonely-runner-eight-and-nine-runners
- Lean: repo lonely-runner-eight-and-nine-runners v1.0.0
- Axioms: propext, Classical.choice, Quot.sound (per repository README; not re-run for this ledger)
- What we checked: statement definitions readable in the repository; the Lean kernel is the check; correspondence of the formal statement to the intended one is a reading of definitions, not human-reviewed
- Source verification: zenodo-api+http-200 2026-12-26

### CASES-008: LRC for up to 20 runners (claimed)

- Status: **CLAIMED-unverified** (source date 2026-12-19)
- Statement: Archive titled 'The lonely runner conjecture holds for up to twenty runners' (1 <= k <= 19) with manuscript, C++ enumerator note, Lean 4 files (his description: pure-kernel Lean for 1 <= k <= 9) and exact-rational verifiers.
- Who: D. H. Silver
- Source: doi:10.5281/zenodo.25420817; https://github.com/silverdavi/lonely-runner
- What we checked: We have not checked this work and make no statement on its correctness. Under our reading we re-computed named sub-claims, listed in CASES-009 to CASES-012; nothing beyond those.
- Source verification: zenodo-api+http-200 2026-12-26
- Notes: Concept DOI 10.5281/zenodo.25305946 (all versions); v3.0.0 record 25420817 dated 2026-12-19; GitHub release v4.0.0 published 2026-12-24T11:08:30Z. The author credits earlier public work of ours in his monograph. Cases beyond k = 9 rely on computation and certificates as described by the author.

### CASES-009: Silver Units800 statement, recomputed under our reading

- Status: **COMPUTED** (source date 2026-12-26)
- Statement: Under our reading (19 positions, one multiple of 160 not divisible by 25, eighteen units mod 800) an exhaustive hierarchical search from modulus 100 to 800 gives support counts 5,024 and 336 at modulus 100 (before and after reduction), 8,062,974 completed supports at 200, 442,355 at 400 and 0 at 800.
- Who: V. Bonfioli (ElVec1o) (re-computation of statements of D. H. Silver)
- Source: doi:10.5281/zenodo.25420817; https://github.com/silverdavi/lonely-runner
- What we checked: exact integer arithmetic; a separate brute-force control at modulus 200; a weakened statement (19 units instead of 18) fails as it must (228 blocked supports at 800); the counts equal those quoted in the author's bundle note. This tests one statement under our reading and says nothing about the rest of the argument.
- Source verification: zenodo-api 2026-12-26
- Notes: Test under our reading of a statement of D. H. Silver (doi:10.5281/zenodo.25305946). Details and limits: reports/VERIFICATION_REPORT.md. Section 1. Computations were run with maintainer code that is not part of this release.

### CASES-010: Silver endpoint bound (19/20)^95, recomputed

- Status: **COMPUTED** (source date 2026-12-26)
- Statement: Under our reading of the author's speed envelope, the three rational inequalities prod h_i / u < (19/20)^95 hold strictly in the three parameter ranges of his Proposition 3.3(ii), by exact big-integer comparison.
- Who: V. Bonfioli (ElVec1o) (re-computation of statements of D. H. Silver)
- Source: doi:10.5281/zenodo.25420817; https://github.com/silverdavi/lonely-runner
- What we checked: exact rationals; the author's bundle speaks of eight exact cases, the paper of three ranges; we checked the three ranges only. Under a guessed reading of the eight intervals (ours, not his) the last interval does not satisfy the inequality; this shows that our guess differs from his, nothing more.
- Source verification: zenodo-api 2026-12-26
- Notes: Test under our reading. Details and limits: reports/VERIFICATION_REPORT.md. Section 2. The mathematical derivation of the bound is the author's; only its arithmetic for the three time sets was recomputed.

### CASES-011: Silver composite tight lifting, recomputed

- Status: **COMPUTED** (source date 2026-12-26)
- Statement: Under our own reduction (our structural lemma, not taken from the author) the lifting statement holds for all Q in [522, 2080] coprime to 20 for both tight sets, by SAT solver verdicts (1,246 of 1,246 unsatisfiable), and the obstruction tuple at Q = 521 is reproduced; extended computationally to Q <= 3600.
- Who: V. Bonfioli (ElVec1o) (re-computation of statements of D. H. Silver)
- Source: doi:10.5281/zenodo.25420817; https://github.com/silverdavi/lonely-runner
- What we checked: SAT solver verdicts (kissat) on CNF files written by our code; a second solver (cadical) on a sample of 180 instances agrees (180 of 180 unsatisfiable); the weakened statement with radius 1/19 is satisfiable in all 94 instances tested, as it must be; the analytic tail Q >= 2081 was not checked; the extension to Q <= 3600 is ours and is not a proof of the tail
- Source verification: zenodo-api 2026-12-26
- Notes: Test under our reading, with a reduction that is ours. Details and limits: reports/VERIFICATION_REPORT.md. Section 3. The obstruction tuple at Q = 521 is an explicit 19-entry list verified by a direct check on all 10,419 grid times; whether it is the author's obstruction we cannot say.

### CASES-012: Silver Bound1536 and Seven1536: partial sub-claims only

- Status: **COMPUTED** (source date 2026-12-26)
- Statement: Statements of D. H. Silver: 19 positions on the 1536 grid at threshold 1/20 with valuation conditions (Bound1536: seven valuation profiles; Seven1536: six profiles). Computed under our reading, and none of it is either statement as a whole: (a) Seven1536, nine (profile, position divisible by 3) cases: an exhaustive hierarchical search, written twice by us with matching per-level counts, finds no counterexample (profile [6,1]: 1.05 CPU-hours); (b) Bound1536, region 'dyadic cover of the 511 dyadic times by at most 17 assigned positions (18 for profile [6])': exhaustive search finds no cover for profiles [4], [5], [6], [5,1] and [4,2]; this excludes counterexamples of one mechanism in those profiles. OPEN, not done: profiles [4,1] and [4,1,1]; the region of covers using all 19 positions (profile [6] beyond gap cases g = 8..11, and every other profile); counterexamples with three or more positions not divisible by 3. A GitHub Actions rerun is in progress at the time of writing and no result of it is claimed.
- Who: V. Bonfioli (ElVec1o) (re-computation of statements of D. H. Silver)
- Source: doi:10.5281/zenodo.25420817; https://github.com/silverdavi/lonely-runner
- What we checked: exact integer search with controls against brute force on small grids; for Seven1536 our reading of the statement was taken from notes and not re-checked against the author's text (UNVERIFIED); we did not reproduce the author's own counts (70,163 and 4,207 dyadic lists), which count a different object; heuristic annealing attempts at all thirteen profiles found nothing, which proves nothing
- Source verification: zenodo-api 2026-12-26
- Notes: We could not reproduce either statement in full under our reading; this does not say that either statement fails, and no refutation is claimed. Details and limits: reports/VERIFICATION_REPORT.md. Sections 4 and 5.

## Shifted

### SHIFT-001: Shifted LRC is false

- Status: **FALSE** (source date 2026-03-25)
- Statement: The shifted lonely runner conjecture (ML(V;s) >= 1/(n+1) for arbitrary starting positions) has explicit counterexamples starting at n = 5, and the Lonely Vector Property of Malikiosis, Santos and Schymura also fails.
- Who: M. Blanco, F. Criado, F. Santos
- Source: https://arxiv.org/abs/2603.24784
- What we checked: not re-derived; the counterexample for n = 5 appears among the data of later work (SHIFT-003)
- Source verification: arxiv-abs 2026-12-26
- Notes: Any proof of the unshifted conjecture must use zero starting positions.

### SHIFT-002: Linear growth of the shifted failure

- Status: **PROVED-unrefereed** (source date 2026-09-20)
- Statement: Writing the infimum of loneliness over n runners with arbitrary shifts as 1/(n+1+E_n): E_n >= floor(n/287), hence E_n grows linearly with E_n <= n-1; also E_n >= 1 for every n >= 95.
- Who: D. Poliakova
- Source: https://arxiv.org/abs/2609.23952
- What we checked: anchor configuration reused in our shifted-threshold work (CPLX-005) with credit; the bound itself not re-proved
- Source verification: arxiv-abs 2026-12-26

### SHIFT-003: Excess densities for the shifted problem (ours)

- Status: **PROVED-unrefereed** (source date 2026-12-26)
- Statement: E_n >= (1/191 - o(1)) n from an extended 9-to-8 local rule and E_n >= (9/1271 - o(1)) n from an extended 19-to-17 rule (Remark 23 of the paper, qualified there).
- Who: V. Bonfioli (ElVec1o)
- Source: doi:10.5281/zenodo.25643511; https://github.com/ElVec1o/lonely-runner-shifted-threshold
- What we checked: paper proof plus exact tests; not formalised in Lean; proofs AI-produced and not read by a human expert
- Source verification: zenodo-api+http-200 2026-12-26
- Notes: Qualifications (prime windows etc.) are in the paper. A larger density claim by another author is SHIFT-004.

### SHIFT-004: Larger shifted excess density (claimed)

- Status: **CLAIMED-unverified** (source date 2026-12-24)
- Statement: The monograph of release v4.0.0 states E(k)/k >= 229971/32520877 (about 1/141.41) for the excess of the shifted problem, labelled Lean-FULL in the author's summary table.
- Who: D. H. Silver
- Source: doi:10.5281/zenodo.25420817; https://github.com/silverdavi/lonely-runner
- What we checked: not checked by us
- Source verification: monograph text read 2026-12-26; zenodo-api+http-200 2026-12-26
- Notes: Read from the text of the release v4.0.0 monograph (dated 2026-12-24) and its table row on shifted excess; the Lean status is as described by the author and was not examined by us. Our own density statement is SHIFT-003.

## Complexity

### CPLX-001: Unshifted loneliness is NP-complete (fixed threshold)

- Status: **PROVED-unrefereed** (source date 2026-12-24)
- Statement: Deciding loneliness of a set of speeds given in binary is NP-complete for the fixed-threshold problem formalised as LONELY in the archive; hardness by reduction from 3-SAT through residue-class gadgets.
- Who: V. Bonfioli (ElVec1o)
- Source: doi:10.5281/zenodo.25602685; https://github.com/ElVec1o/lonely-runner-np-complete
- What we checked: fresh-reader passes over the archive definitions and the final statements were made before release of v1.4.0; no human expert has read it
- Source verification: zenodo-api+http-200 2026-12-26
- Notes: Archive v1.4.3; concept DOI 10.5281/zenodo.25525017. Earlier versions of the NP argument: 10.5281/zenodo.25549988 (v1.2.1, 2026-12-23).

### CPLX-002: NP-completeness chain in Lean 4

- Status: **FORMALISED-Lean** (source date 2026-12-23)
- Statement: lonely_np_complete: LONELY lies in NPtm and every SerPT NPtm language polynomial-time reduces to it, in Lean 4 relative to Mathlib's multi-stack TM2 machine model with tree serialisation.
- Who: V. Bonfioli (ElVec1o)
- Source: doi:10.5281/zenodo.25582620; https://github.com/ElVec1o/lonely-runner-np-complete
- Lean: repo lonely-runner-np-complete v1.4.0 (88 modules, AxiomAudit)
- Axioms: propext, Classical.choice, Quot.sound (audit of 5,215 constants per release notes; clean-copy build record in v1.4.1, DOI 10.5281/zenodo.25597100)
- What we checked: clean-copy build recorded by us; the statement is relative to the stated machine model
- Source verification: zenodo-api+http-200 2026-12-26
- Notes: Limits: relative to NPtm on Mathlib TM2 and SerPT serialisation; not single-tape, not encoding-independent, not strong NP-hardness. Concept DOI 10.5281/zenodo.25525017.

### CPLX-003: Polynomial-time soundness and NP membership in Lean

- Status: **FORMALISED-Lean** (source date 2026-12-24)
- Statement: Companion paper: polynomial-time soundness, NP membership and NP-hardness for the lonely runner problem in Lean 4, relative to NPtm on Mathlib TM2.
- Who: V. Bonfioli (ElVec1o)
- Source: doi:10.5281/zenodo.25599223; https://github.com/ElVec1o/lonely-runner-lean-formalisation
- Lean: repo lonely-runner-lean-formalisation v1.0.0
- Axioms: as for CPLX-002
- What we checked: as for CPLX-002
- Source verification: zenodo-api+http-200 2026-12-26
- Notes: Its related-work note names earlier formalisations of NP-completeness in Coq and Isabelle and Complexitylib in Lean 4 (web pages only).

### CPLX-004: Shifted problem is NP-complete at the threshold 1/N (Theorem 8.1, item 1)

- Status: **PROVED-unrefereed** (source date 2026-12-24)
- Statement: Theorem 8.1 (item 1) of the v4.0.0 monograph: for k distinct binary speeds and N = k + 1, deciding the shifted problem at the exact threshold 1/N with prescribed rational phases is NP-complete under deterministic many-one reductions. Items 2 to 4 concern universal phases and are not summarised here.
- Who: D. H. Silver
- Source: doi:10.5281/zenodo.25420817; https://github.com/silverdavi/lonely-runner
- What we checked: statement read by us in the monograph text; proof not read or refereed by us
- Source verification: monograph text read 2026-12-26; http-200+release-notes 2026-12-26
- Notes: Release v4.0.0 published 2026-12-24T11:08:30Z; the monograph is dated 2026-12-24. The Zenodo record 25420817 (v3.0.0) was not read for this statement. The monograph cites earlier public work of ours (10.5281/zenodo.25549988, 1.2.1) for NP-completeness at fixed rational thresholds.

### CPLX-005: Shifted problem is NP-complete at the threshold 1/(n+1) (ours)

- Status: **PROVED-unrefereed** (source date 2026-12-24)
- Statement: With speeds and shifts in binary, deciding ML(V;s) >= 1/(n+1) is NP-complete; hard instances exist for every n >= n0 (n0 = 64 s^4 in v1.2.0); it is NP-hard to separate value exactly 1/(n+1) from values below 1/(n+1) - 1/(4(n+1)^2); two-sided gap and strict form; thresholds c/(n+1) for rational c in (255/256, 1].
- Who: V. Bonfioli (ElVec1o)
- Source: doi:10.5281/zenodo.25613690; https://github.com/ElVec1o/lonely-runner-shifted-threshold
- What we checked: Zenodo record created 2026-12-24T20:24Z (v1.0.0); we read the cited work of CPLX-004 after this release (as stated in our v1.0.2)
- Source verification: zenodo-api+http-200 2026-12-26
- Notes: Both CPLX-004 and CPLX-005 are stated here as dated facts; no ordering beyond the timestamps is asserted. Later versions: 1.0.2 = 10.5281/zenodo.25640596, 1.2.0 = 10.5281/zenodo.25643511; concept DOI 10.5281/zenodo.25613689. Nothing is claimed about the unshifted conjecture.

### CPLX-006: Shifted NP-completeness in Lean (reduction chain)

- Status: **FORMALISED-Lean** (source date 2026-12-26)
- Statement: shlonely1_np_complete in Lean 4 relative to NPtm, for the non-strict problem at exactly 1/(n+1); not the strict or two-sided promise versions.
- Who: V. Bonfioli (ElVec1o)
- Source: doi:10.5281/zenodo.25643511; https://github.com/ElVec1o/lonely-runner-shifted-threshold
- Lean: repo lonely-runner-shifted-threshold v1.2.0 (93-module CI job)
- Axioms: propext, Classical.choice, Quot.sound (GitHub Actions run 51865509333, 2026-12-25, per README)
- What we checked: CI result recorded in the repository; not re-run for this ledger
- Source verification: zenodo-api+http-200 2026-12-26

### CPLX-007: Covering radius of lonely-runner zonotopes is Pi_2-hard to approximate (weak sense)

- Status: **PROVED-unrefereed** (source date 2026-12-24)
- Statement: Approximating the covering radius of lonely-runner zonotopes is Pi_2-hard in the weak sense; version 1.1.0 ships completeness proofs and code and withdraws an earlier vertex claim.
- Who: V. Bonfioli (ElVec1o)
- Source: doi:10.5281/zenodo.25604679; https://github.com/ElVec1o/lonely-runner-zonotope-hardness
- What we checked: no Lean for this paper
- Source verification: zenodo-api+http-200 2026-12-26
- Notes: Version 1.0.0 = 10.5281/zenodo.25553524 (2026-12-23); concept DOI 10.5281/zenodo.25553523.

## Covering

### COVER-001: Rifford's covering reformulation

- Status: **PROVED-unrefereed** (source date 2021-11-25)
- Statement: An upper bound on the time at which a runner becomes lonely, in terms of a number of rounds is equivalent to a covering problem in dimension n-2; the conjecture is proved there for n = 3, 4, 5, 6.
- Who: L. Rifford
- Source: https://arxiv.org/abs/2111.13688
- What we checked: definitions re-formalised in Lean by us (COVER-002)
- Source verification: arxiv-abs 2026-12-26
- Notes: Journal status not checked (UNVERIFIED). Our index d (number of speeds besides the base runner, threshold 1/(d+2)) is related to the paper's n by the definitions in the Lean files.

### COVER-002: Covering at infinity; bounded lonely times for seven runners

- Status: **FORMALISED-Lean** (source date 2026-12-08)
- Statement: Manuscript, Lean 4 proofs and certificate programs defining riffordN and proving covering statements used for N_d.
- Who: V. Bonfioli (ElVec1o)
- Source: doi:10.5281/zenodo.24966639; https://github.com/ElVec1o/covering-at-infinity
- Lean: repo covering-at-infinity v1.0.1 (latest version 1.0.2 = 10.5281/zenodo.25602784)
- Axioms: standard axioms expected per README; not re-run for this ledger
- What we checked: definitions are the basis of COVER-003 and COVER-004
- Source verification: zenodo-api+http-200 2026-12-26
- Notes: Concept DOI 10.5281/zenodo.24953579.

### COVER-003: N_5 = 2

- Status: **FORMALISED-Lean** (source date 2026-12-10)
- Statement: The Lean statement riffordN 5 = 2 (N_d = least N such that the covering by K_{[0,N-1]}(delta_d) holds, delta_d = 1/(d+2)).
- Who: V. Bonfioli (ElVec1o)
- Source: doi:10.5281/zenodo.25022471; https://github.com/ElVec1o/rifford-n5-lean
- Lean: repo rifford-n5-lean v1.0.1 (v1.0.0 = 10.5281/zenodo.25018590)
- Axioms: standard axioms per README (4,392 files matched; text scan without sorry or native_decide)
- What we checked: built module by module in our development tree; the README states the scope
- Source verification: zenodo-api+http-200 2026-12-26
- Notes: Concept DOI 10.5281/zenodo.25018589. That the Lean definition is the intended mathematical problem is a reading of the definitions.

### COVER-004: N_6 = 2

- Status: **FORMALISED-Lean** (source date 2026-12-11)
- Statement: The Lean statement riffordN 6 = 2, assembled from 4,542 certificate parts checked in exact arithmetic.
- Who: V. Bonfioli (ElVec1o)
- Source: doi:10.5281/zenodo.25073908; https://github.com/ElVec1o/rifford-n6
- Lean: repo rifford-n6 v1.0.1; CI run 48797468137
- Axioms: propext, Classical.choice, Quot.sound (final job output 'FINAL PASS: riffordN 6 = 2, standard axioms only')
- What we checked: CI run recorded in the repository (122 jobs); statement scope as in COVER-003
- Source verification: zenodo-api+http-200 2026-12-26
- Notes: A second Zenodo version record 25074694 of the same concept (10.5281/zenodo.25073907) belongs to a data pre-release and is not a paper version.

### COVER-005: One-round constant Delta^1_6 = 1/9

- Status: **PROVED-unrefereed** (source date 2026-12-12)
- Statement: Computer-assisted proof, with ten finite statements, that the one-round constant for six runners is 1/9 on all of [1,inf)^6; a conditional Lean 4 theorem reduces to the finite statements.
- Who: V. Bonfioli (ElVec1o)
- Source: doi:10.5281/zenodo.25133674; https://github.com/ElVec1o/rifford-delta6
- Lean: conditional Lean reduction in repo rifford-delta6 v1.0.0
- What we checked: certificates checked by Rust and C programs; Lean covers the reduction only
- Source verification: zenodo-api+http-200 2026-12-26
- Notes: Concept DOI 10.5281/zenodo.25133673.

## Tight classification

### SPEED-001: Four speeds below 1/4

- Status: **PROVED-unrefereed** (source date 2026-10-28)
- Statement: Classification of primitive sets of four to seven speeds with ML < 1/n (n = 4: {1,2,3,4k}, {x,y,x+y,x+2y} with conditions, {1,3,4,14}).
- Who: H. Yi, K. Gill, R. Kim, B. Bu
- Source: https://arxiv.org/abs/2610.40694
- What we checked: our exhaustive enumeration of primitive quadruples (largest entry 511) agrees with their Theorem 1.1
- Source verification: arxiv-abs 2026-12-26

### SPEED-002: Four-speed spectrum below 1/4 in Lean

- Status: **FORMALISED-Lean** (source date 2026-11-19)
- Statement: Lean 4 formalisation of the four-speed spectrum below 1/4 (formalisation of a theorem of Yi, Gill and Bu).
- Who: V. Bonfioli (ElVec1o)
- Source: doi:10.5281/zenodo.24357910; https://github.com/ElVec1o/lonely-runner-four-speed
- Lean: repo lonely-runner-four-speed v1.0.0
- Axioms: propext, Classical.choice, Quot.sound for 24 theorems (per README)
- What we checked: axiom printout recorded in the repository
- Source verification: zenodo-api+http-200 2026-12-26

### SPEED-003: Five-speed spectrum below 1/5 in Lean

- Status: **FORMALISED-Lean** (source date 2026-11-22)
- Statement: Kernel-checked proof of the five-speed spectrum below 1/5, no hypothesis left over.
- Who: V. Bonfioli (ElVec1o)
- Source: doi:10.5281/zenodo.24443755; https://github.com/ElVec1o/lonely-runner-five-speed
- Lean: repo lonely-runner-five-speed v1.0.2
- Axioms: propext, Classical.choice, Quot.sound (per README)
- What we checked: build of 17,598 modules documented in the README
- Source verification: zenodo-api+http-200 2026-12-26
- Notes: Concept DOI 10.5281/zenodo.24358071.

### SPEED-004: Six-speed classification below 1/6 in Lean

- Status: **FORMALISED-Lean** (source date 2026-12-12)
- Statement: Kernel-checked classification of six-speed sets with maximum loneliness below 1/6 (Theorem 1.10 of the repository), including the odd-denominator statement cor_6_2_odd_den.
- Who: V. Bonfioli (ElVec1o)
- Source: https://github.com/ElVec1o/lrc-six-speed-lean
- Lean: repo lrc-six-speed-lean v1.1.3; CI run 48959171631 (15,596 modules)
- Axioms: propext, Classical.choice, Quot.sound (per README)
- What we checked: CI run recorded in the repository
- Source verification: http-200 2026-12-26
- Notes: No Zenodo DOI for this repository was verified (UNVERIFIED). Cordella's conjecture 6.2 for six speeds is in arXiv 2609.03444.

### SPEED-005: Six-speed spectra below 1/6 (earlier public statement)

- Status: **CLAIMED-unverified** (source date 2026-11-30)
- Statement: Zenodo record 'Primitive six-speed spectra below one sixth', version 2.1, as described in its metadata.
- Who: Rolling Bear
- Source: doi:10.5281/zenodo.24688489
- What we checked: not checked by us beyond the record metadata
- Source verification: zenodo-api 2026-12-26
- Notes: Concept DOI 10.5281/zenodo.24432049; version 1.0 (10.5281/zenodo.24432050, 2026-11-22) is titled 'Odd reduced denominators below one sixth for six integral speeds'. Included for dated context only.

### SPEED-006: Seven speeds with loneliness at most 1/8 in Lean

- Status: **FORMALISED-Lean** (source date 2026-12-10)
- Statement: Lean 4 proof of the classification of seven-speed sets with ML at most 1/8.
- Who: V. Bonfioli (ElVec1o)
- Source: doi:10.5281/zenodo.25056050; https://github.com/ElVec1o/seven-speeds-lean
- Lean: repo seven-speeds-lean v1.0.2 (v1.0.0 = 10.5281/zenodo.24980248)
- Axioms: propext, Classical.choice, Quot.sound; clean rebuild on GitHub Actions run 48101831850 (2026-12-09) per our records
- What we checked: clean rebuild recorded; the statement is also treated in the work of the 1337isnot1337 account and in arXiv 2610.40694
- Source verification: zenodo-api+http-200 2026-12-26
- Notes: Concept DOI 10.5281/zenodo.24980247. Other public treatments of the same statement exist (see SPEED-007, SPEED-001).

### SPEED-007: Tight classes and spectra (other repositories)

- Status: **CLAIMED-unverified** (source date 2026-11-18)
- Statement: The repository states tight and near-tight classifications for several speed counts (seven, eight, nine and beyond).
- Who: 1337isnot1337 (GitHub account)
- Source: https://github.com/1337isnot1337/solved-conjectures
- What we checked: repository existence checked; claims not verified by us
- Source verification: http-200+api 2026-12-26
- Notes: Date is the repository creation date. Our earlier private comparison found matching second values (3/23 and 2/17) for seven and eight speeds. Lean content of that repository not examined.

### SPEED-008: Lean formalisation for n up to 7 and beyond (other repository)

- Status: **FORMALISED-Lean** (source date 2026-09-24)
- Statement: Repository describes a Lean 4 formalisation of the conjecture for n = 3..7 (axiom-clean per its description), with further modules for n = 8.
- Who: mia-research (GitHub account)
- Source: https://github.com/mia-research/lonely-runner-lean
- Lean: repo mia-research/lonely-runner-lean
- Axioms: per its description; not checked by us
- What we checked: repository existence checked
- Source verification: http-200+api 2026-12-26
- Notes: Date is the repository creation date.

### SPEED-009: Classification of one-entry tight modifications

- Status: **PROVED-unrefereed** (source date 2026-08-01)
- Statement: For n >= 4 a set ([n-1] minus {r}) union {w}, w >= n, is tight iff it is of Goddyn-Wong type or one of two sporadic sets {1,3,4,7} and {1,3,4,5,9}.
- Who: Y. Zhang
- Source: https://arxiv.org/abs/2608.13599
- What we checked: our exact computations on one-entry sets agree in the ranges we tested
- Source verification: arxiv-abs 2026-12-26
- Notes: Related work of ours: SPEED-010.

### SPEED-010: Exact loneliness values of one-entry dilations; failure of Kravitz's original spectrum conjecture

- Status: **FORMALISED-Lean** (source date 2026-11-25)
- Statement: Exact values of ML for dilated one-entry replacements of {1,...,N}, and the failure of the form s/(ns+1) for n congruent to 1 mod 6.
- Who: V. Bonfioli (ElVec1o)
- Source: doi:10.5281/zenodo.24531060; https://github.com/ElVec1o/lonely-runner-one-entry-values
- Lean: Lean sources: repo lonely-runner-near-tight-lean v1.0.0 (10.5281/zenodo.24531012)
- Axioms: standard axioms per the Lean-sources README (clean build covers module group Gap.All only)
- What we checked: limits of the clean build stated in the Lean-sources README
- Source verification: zenodo-api+http-200 2026-12-26
- Notes: v1.0.1; v1.0.0 = 10.5281/zenodo.24531020; concept DOI 10.5281/zenodo.24531019.

### SPEED-011: Counterexamples to Kravitz's original spectrum statement

- Status: **PROVED-unrefereed** (source date 2026-09-03)
- Statement: For n = 4 there are values with q different from np+1 below 1/n; Cordella studies the six-speed analogue and proves that all but finitely many six-speed tuples with ML < 1/6 have ML = (P-1)/(6P).
- Who: F. Cordella (and Fan and Sun, as cited there)
- Source: https://arxiv.org/abs/2609.03444
- What we checked: our Lean statement cor_6_2_odd_den (SPEED-004) addresses the odd-denominator part
- Source verification: arxiv-abs 2026-12-26
- Notes: The Fan-Sun primary source was not located in this run (UNVERIFIED); it is named in the abstract of 2609.03444.

## Spectrum

### SPEC-001: Exact spectrum catalogue and checker

- Status: **COMPUTED** (source date 2026-12-25)
- Statement: Rust crate with two separate exact algorithms for ML(V), certificate checker, and tables: tight sets n <= 13, second value n = 2..8 (2/5, 2/7, 2/9, 2/11, 5/33, 3/23, 2/17), one-entry values N <= 60, K(n) for n <= 211.
- Who: V. Bonfioli (ElVec1o)
- Source: doi:10.5281/zenodo.25641494; https://github.com/ElVec1o/lonely-runner-spectrum-catalogue
- Lean: Lean files in repo, 38 modules, CI run 51849685493
- Axioms: standard axioms for 38 key theorems (per README)
- What we checked: every row checked by both algorithms; completeness labels per table
- Source verification: zenodo-api+http-200 2026-12-26
- Notes: Version 0.2.0; v0.1.0 = 10.5281/zenodo.25607853; concept DOI 10.5281/zenodo.25607852.

## Dense window

### WINDOW-001: Speeds in [1, 1.2 n] and the 2n target

- Status: **PROVED-unrefereed** (source date 2017-01-09)
- Statement: The conjecture holds for speeds up to 1.2 n and 2n is named as a natural target; also Problem 6 of the Perarnau-Serra survey.
- Who: T. Tao
- Source: https://arxiv.org/abs/1701.02048
- What we checked: -
- Source verification: arxiv-abs 2026-12-26
- Notes: Journal status not checked (UNVERIFIED).

### WINDOW-002: Theorem D: dense window for prime 2m+1

- Status: **FORMALISED-Lean** (source date 2026-11-13)
- Statement: If 2m+1 is prime, every set of m positive integers at most 2m has ML >= 1/(m+1); proof in three cases (a velocity 1 missing; some q <= m+1 divides nothing; full resonance with a pair summing to 2m+1).
- Who: V. Bonfioli (ElVec1o)
- Source: doi:10.5281/zenodo.24189338; https://github.com/ElVec1o/lonely-runner-covering
- Lean: theorem dense_floor_of_prime in the covering repository (v1.6.0)
- Axioms: standard axioms per README for the Lean statements listed; not re-run for this ledger
- What we checked: also verified exhaustively for small m; the README states the dense window is not claimed for any m >= 127 with 2m+1 composite
- Source verification: zenodo-api+http-200 2026-12-26
- Notes: Concept DOI 10.5281/zenodo.23435304. Open: composite 2m+1 beyond the checked range. A broader range (windows [1,2N], N <= 12,735) is claimed by another author (CASES-008, UNVERIFIED).

## Random runners

### RANDOM-001: Rates for random lonely runners (Part I)

- Status: **PROVED-unrefereed** (source date 2026-12-24)
- Statement: P(ML(V) < delta) behaves like N^(-c) on (1/(c+2), 1/(c+1)) (staircase, unconditional for c <= 6); explicit constants; typical gap N^(-1/(n-1)); the corner conjecture for j >= 5 is refuted.
- Who: V. Bonfioli (ElVec1o)
- Source: doi:10.5281/zenodo.25606018; https://github.com/ElVec1o/lonely-runner-random-runners
- What we checked: three AI referee passes of the same model family; nothing machine-checked
- Source verification: zenodo-api+http-200 2026-12-26
- Notes: Concept DOI 10.5281/zenodo.25606017. Part II corrects and extends parts of Part I (RANDOM-002).

### RANDOM-002: Random lonely runners, Part II

- Status: **PROVED-unrefereed** (source date 2026-12-26)
- Statement: Exact co-rank lemma, rank reduction, root tori A_2, B_2, G_2, three speeds below 1/3, gap tail; corner laws at 1/5, 1/7, 1/8 and the four-speed limit are conditional on arXiv 2610.40694.
- Who: V. Bonfioli (ElVec1o)
- Source: doi:10.5281/zenodo.25643980; https://github.com/ElVec1o/lonely-runner-random-runners-part-ii
- Lean: Lean 26 modules for version 1.0.0 (CI run 51849988097); none for 1.1.0 additions
- Axioms: standard axioms for version 1.0.0 files (per README)
- What we checked: parts marked conditional in the paper are conditional on unrefereed preprints
- Source verification: zenodo-api+http-200 2026-12-26
- Notes: Version 1.1.0; version 1.0.0 = 10.5281/zenodo.25641632; concept DOI 10.5281/zenodo.25641631.

## Worst lonely time

### WORST-001: Worst lonely time S_k (S_1..S_5)

- Status: **FORMALISED-Lean** (source date 2026-12-24)
- Statement: The repository states, in Lean, S_1..S_5 = 1/2, 2/3, 3/4, 31/45, 95/66 for the supremum of the least good times at threshold 1/(k+1), and S_6 <= 55/42 at paper level.
- Who: Dubats (GitHub account manthedan)
- Source: https://github.com/manthedan/lonely-runner-formal
- Lean: repo manthedan/lonely-runner-formal
- Axioms: not checked by us
- What we checked: definitions compared by reading: under our reading S_k equals T_(k-1)(1/(k+1)) of our own private notation, and suprema over distinct and repeated speeds coincide; our own corresponding computations and Lean files are not released and are not cited; the Lean files of the repository were not run by us
- Source verification: http-200+api 2026-12-26
- Notes: Date is the date of the author's Lean push per our records (the manuscript is in the repository history from 2026-12-23). Open items stated by the author: formalisation of S_6 <= 55/42, finiteness of S_k for k >= 6. These are dated facts; no ordering is asserted.

## Structure of counterexamples

### OTHER-001: Relations among counterexample speeds

- Status: **PROVED-unrefereed** (source date 2026-09-05)
- Statement: Any counterexample or tight instance has a nonzero integer relation m with m.n = 0 and 0 < ||m||_1 <= min(2k+3, ((k+1)/(k-1)) flt(k)).
- Who: M. Beck, S. Everett
- Source: https://arxiv.org/abs/2609.06259
- What we checked: not re-derived by us
- Source verification: arxiv-abs 2026-12-26
- Notes: Journal status not checked (UNVERIFIED).
