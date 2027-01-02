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
- Statement: Statements of D. H. Silver: 19 positions on the 1536 grid at threshold 1/20 with valuation conditions (Bound1536: seven valuation profiles; Seven1536: six profiles). Computed under our reading, and none of it is either statement as a whole. (a) Seven1536, nine (profile, position divisible by 3) cases: an exhaustive hierarchical search, written twice by us with matching per-level counts, finds no counterexample (profile [6,1]: 1.05 CPU-hours). (b) Bound1536, region 'dyadic cover of the 511 dyadic times by at most 17 assigned positions (18 for profile [6])': exhaustive search finds no cover for profiles [4], [5], [6], [5,1] and [4,2]. (c) Added 2026-12-28 (GitHub Actions runs of 2026-12-26/27, 127 gap cases each): profiles [4,1] and [4,1,1] at at most 17 assigned positions: 0 covers (43,931,992,100 and 146,783,306,766 nodes; runs 51935624696 and 51935649661). (d) Profile [6] at at most 19 assigned positions (run 51935637373, 84,741,055,821 nodes): 62 dyadic covers in 12 of the 127 gap cases (g = 13, 15, 16, 17, 19, 20, 21, 22, 25, 27, 29, 37); a leaf dump (CI run 52000783222 for 60 leaves, one local run for the 2 leaves of g = 37) shows that for all 62 the second phase (residues modulo 3) finds no assignment that blocks all times, so no configuration of at most 19 positions blocks in this region. Under our reading the searched region (gap-canonical form, modulus 2^9, threshold 1/20, the pruning of our engine) is therefore free of counterexamples for profiles [4], [5], [6], [5,1], [4,2] (17 or 18 positions), [4,1] and [4,1,1] (17 positions), and for profile [6] at 19 positions. OPEN, not done: the 19-position region for profiles other than [6]; counterexamples with three or more positions not divisible by 3 in profiles other than [4], [5], [6]; the GitHub Actions rerun of profile [4,2] for gap cases 77 to 127 (done locally only).
- Who: V. Bonfioli (ElVec1o) (re-computation of statements of D. H. Silver)
- Source: doi:10.5281/zenodo.25420817; https://github.com/silverdavi/lonely-runner
- What we checked: exact integer search with controls against brute force on small grids, kill and resume tests, and (for the 2026-12-26/27 runs) controls jobs in every CI run and split controls (42 of 42 sums of sub-shards equal the whole); for Seven1536 our reading of the statement was taken from notes and not re-checked against the author's text (UNVERIFIED); we did not reproduce the author's own counts (70,163 and 4,207 dyadic lists), which count a different object; older local counts for profile [6], 19 positions, gap cases g = 8..11 differ slightly from the CI and current-build counts (g = 8: 6,017,671 against 6,017,663; both give 0 covers); the cause of the difference was not identified; heuristic annealing attempts at all thirteen profiles found nothing, which proves nothing
- Source verification: zenodo-api 2026-12-26; CI results read from run artifacts with checked checksums 2026-12-27
- Notes: We could not reproduce either statement in full under our reading; this does not say that either statement fails, and no refutation is claimed. The 2026-12-28 update closes the items (c) and (d) above under our reading; it is a statement about our computation of the region, not about anybody's proof. Details and limits: reports/VERIFICATION_REPORT.md, Sections 4, 5 and 7.

### CASES-013: General AP-plus-two theorem for n >= 11 (Olev)

- Status: **CLAIMED-unverified** (source date 2026-12-28)
- Statement: For every integer n >= 11, a >= 1, d >= 1 and positive integers x < y not in I = {a, a+d, ..., a+(n-3)d}, the n-speed set V = I together with {x,y} has a time t with ||vt|| >= 1/(n+1) for all v in V (n moving runners). The proof divides out gcd(V) and closes five exhaustive arithmetic branches by clock arguments (prime-power, two-prime, CRT, shifted clocks, lap windows). A corollary combines it with published computer verifications for n <= 14 to cover the family for all n. The open problems listed are the unconstrained conjecture and AP-plus-k for k >= 3.
- Who: J. Olev
- Source: doi:10.5281/zenodo.25719776; https://zenodo.org/records/25719776
- What we checked: Not checked as a whole. Read in part on 2026-12-29: Lemmas 4 to 6 and 8 to 12 and the branch a = 1 (Section 7.1), and part of Case 4B (Section 7.4.2); Sections 3 to 6 and 7.2, 7.3, 7.4.1, 8 were not read. Computed by us (exact integers; ML as the maximum over t = a/(u+v)): n = 11 with a <= 6, d <= 4, x < y <= 70 not in I: 43,920 sets, 0 with ML < 1/(n+1); n = 12, same box: 42,480 sets, 0 violations; n = 11, 12 with a <= 4, d <= 8, x < y <= 90: 103,680 and 101,120 sets, 0 violations; a random sample with a <= 40, d <= 12, x, y <= 300: 7,467 (n = 11) and 7,425 (n = 12) sets, 0 violations. Equality ML = 1/(n+1) occurs only at the consecutive set. These tests are consistent with the statement and do not check the proof.
- Source verification: zenodo-api 2026-12-29; text read in part 2026-12-29
- Notes: Version 1.0 created 2026-12-28 (paper dated 27 December 2026); single author; AI assistance for verification checks and typesetting stated in the record. The case a = d = 1 has the form {1,...,n-2} with two added speeds, which is the form of the time window statement J(2) of TWIN-001 (a statement about times in a window, which this record does not make).

### CASES-014: Up to ten replacements by arbitrary integers (fireicecup repository)

- Status: **CLAIMED-unverified** (source date 2026-12-26)
- Statement: README of the repository: any set of n distinct positive integers with at most ten entries above n satisfies ML >= 1/(n+1), the entries above n being unbounded. The base case N <= 20 is taken from the preprint of D. H. Silver (CASES-008) and is not replayed; for ten replacements the cutoff is N = 426 and the finite cases N = 21,...,426 are searched by a C++17 program (1,777 jobs); a PROOF.md is in the repository. The README states that it makes no claim of formal proof, peer review or priority.
- Who: fireicecup (GitHub account)
- Source: https://github.com/fireicecup/lonely-runner-replacements
- What we checked: README read on 2026-12-29; the C++ search and PROOF.md were not run or read in detail; nothing computed by us. The result is conditional, as stated, on the base case N <= 20 of CASES-008 and on the correctness of the search campaign.
- Source verification: github-api 2026-12-29
- Notes: The repository shows one commit, dated 2026-12-26 (UTC). The README states a review by an AI system on 26 December 2026. Sets of the form {1,...,m} with k <= 10 added speeds are inside this family; the statement concerns ML, not a time window (TWIN-001).

### CASES-015: LRC for n<=20 runners (claimed): shipped arithmetic of the k=10..19 route, recomputed

- Status: **CLAIMED-unverified** (source date 2026-12-19)
- Statement: Release v3.0.0 (2026-12-19) of the archive of CASES-008: for k=10..18 an induction on an lcm bound with 586 prime gates from C++ covering searches, and at k=19 a base of 128 together with 92 primes (his Priced.lean list; his Uniform.lean plan for k=19 lists 94). Under our reading the geometry lemmas are given as prose proofs, and the Lean theorems for n>=11 take geometry bounds, gate receipts and search outputs as hypotheses. Submitted to Bull. Aust. Math. Soc.; not refereed.
- Who: D. H. Silver
- Source: doi:10.5281/zenodo.25420817; https://github.com/silverdavi/lonely-runner/releases/tag/v3.0.0
- What we checked: We have not checked this work and make no statement on its correctness. Under our reading we re-computed, in exact Rust integer and rational arithmetic and only on the shipped data, the arithmetic of the floor, lcm and cell data: 925 of 925 floor inequalities at k=19, ten of ten comparisons C_k <= L_k for k=10..19, and 27 of 27 cells (351 prefix inequalities) reproduce. The k=19 comparison depends on which prime list is meant (92 primes in the floor route, 94 primes in the Uniform.lean plan); we did not resolve which is intended. His shipped inventory still lists 17 rows for k=19 as pending, while his text states none; we did not trace this. The prime gates (C++ searches) and the geometry lemmas were not examined by us.
- Source verification: local exact-Rust recomputation 2026-12-29; zenodo-api 2026-12-26
- Notes: Related to CASES-008 (same archive; CASES-009 to CASES-012 are other named sub-claims). The unrefereed claim of Allikvere for n=14 and n=15 (CASES-006) is a separate claim and is kept separate; if both claims hold, the open range for the unconstrained conjecture would start above 20 runners. The author credits earlier public work of ours in his monograph. No contact with the author.

### CASES-016: Replacements of a dilated interval without height bound; twenty-speed classification (Demin, claimed)

- Status: **CLAIMED-unverified** (source date 2027-01-02)
- Statement: As stated in the record: start from {D, 2D, ..., (N-1)D}, delete r terms and insert r distinct integers outside it, no bound on the height. Theorem A: if 96r <= N then L(V) >= 1/N; equality forces a distinct partner for each deleted term, and an insertion outside the multiples of D, or a deleted term coprime to N, forces strict inequality. Theorem B: 15r <= N under local conditions on q/phi(q) at the deleted terms. Theorem C: at least N-1-r speeds in D{1,3,...,2N-1} and 18r <= N give L > 1/N. Theorem D: for twenty speeds, sets with at least 20, 19 or 18 entries among the 100, 64 or 38 smallest multiples of a step (with the other entries free) have L > 1/21 except the dilates of {1,...,20}.
- Who: D. Demin
- Source: doi:10.5281/zenodo.25885723; https://zenodo.org/records/25885723
- What we checked: Not checked by us. Under our reading, 2027-01-02, we read the abstract, the statements of Theorems A to D and the section relating the result to other work in the PDF of the record; we did not read or check any proof and ran no computation on it. We make no statement on its correctness.
- Source verification: zenodo-api 2027-01-02 (created and published 2027-01-02); PDF read 2027-01-02
- Notes: Described in the record as computer-assisted; no Lean sources and no statement on AI use were seen by us. Overlap, under our reading: the time-window statements J(k,m) of TWIN-001 (10.5281/zenodo.24721483) concern the existence of a lonely time for [m] together with k added speeds, a different statement from the height-free threshold L >= 1/N above, so the two are not in conflict; both treat finite replacements of an interval-like set. The record relates itself to Pezzullo (a 700r <= N statement, not located by us), Alvarez, Wang and Silver (CASES-008); its reference list does not contain our records (read 2027-01-02). Related ledger rows: CASES-013, CASES-014, SPEED-009, SPEED-010.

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

- Status: **PROVED-unrefereed** (source date 2026-12-25)
- Statement: E_n >= (1/191 - o(1)) n from an extended 9-to-8 local rule and E_n >= (9/1271 - o(1)) n from an extended 19-to-17 rule (Remark 23 of the paper, qualified there).
- Who: V. Bonfioli (ElVec1o)
- Source: doi:10.5281/zenodo.25642359; https://github.com/ElVec1o/lonely-runner-shifted-threshold
- What we checked: paper proof plus exact tests; not formalised in Lean; proofs AI-produced and not read by a human expert
- Source verification: zenodo-api+http-200 2026-12-26; corrected 2026-12-29: records 25642359 (v1.1.0, created 2026-12-25T22:26:55Z) and 25643511 (v1.2.0, created 2026-12-26T00:12:12Z) re-read in the Zenodo API, GitHub release dates v1.1.0 2026-12-25T22:26:50Z and v1.2.0 2026-12-26T00:12:07Z
- Notes: Correction (unreleased, on main since 2026-12-29): version 0.1.6 and earlier gave the source of these densities as v1.2.0 (DOI 10.5281/zenodo.25643511, 2026-12-26). The densities 1/191 and 9/1271 are already in v1.1.0 (DOI 10.5281/zenodo.25642359, GitHub release 2026-12-25 22:26:50 UTC; Remark 'Extended rules and excess densities; qualified'); v1.2.0 (2026-12-26 00:12:07 UTC) is a later version of the same repository. Qualifications (prime windows etc.) are in the paper. Earlier public density for the same E(n) by another author: SHIFT-004 (D. H. Silver, v3.0.0, 1/141.41, 2026-12-19) and his v2.0.0 (2026-12-16, see SHIFT-005); a larger density claim is SHIFT-005. No priority statement is made.

### SHIFT-004: Larger shifted excess density (claimed)

- Status: **CLAIMED-unverified** (source date 2026-12-24)
- Statement: The monograph of release v4.0.0 states E(k)/k >= 229971/32520877 (about 1/141.41) for the excess of the shifted problem, labelled Lean-FULL in the author's summary table.
- Who: D. H. Silver
- Source: doi:10.5281/zenodo.25420817; https://github.com/silverdavi/lonely-runner
- What we checked: not checked by us
- Source verification: monograph text read 2026-12-26; zenodo-api+http-200 2026-12-26
- Notes: Read from the text of the release v4.0.0 monograph (dated 2026-12-24) and its table row on shifted excess; the Lean status is as described by the author and was not examined by us. Our own density statement is SHIFT-003. Concept DOI of the Silver archive (all versions): 10.5281/zenodo.25305946; the version DOI cited in this row (25420817) is v3.0.0.

### SHIFT-005: Shifted excess density beyond 1/88 and E(n) >= floor(n/88) (claimed)

- Status: **CLAIMED-unverified** (source date 2026-12-27)
- Statement: Short paper of release v4.1.0 (dated 2026-12-26 in the paper, GitHub release 2026-12-27): with E(n) = 1/Gamma(n) - (n+1) for n distinct positive integer velocities and free real phases, liminf E(n)/n >= A/(1-A) > 1/87.95392 (reciprocal 87.95391300159505) from 24 new rational-phase rules combined with 44 baseline rules over 28 auxiliary primes; E(n) >= floor(n/88) for every n >= 1,787,820 and explicit values up to n = 5*10^8; a second, greedy construction gives liminf E(n)/n > 1/87.965. Stated in the paper as exact rational and integer arithmetic in a Python 3.11+ bundle; the paper says it involves no formal proof assistant.
- Who: D. H. Silver
- Source: doi:10.5281/zenodo.25305946; https://github.com/silverdavi/lonely-runner/releases/tag/v4.1.0
- What we checked: We have not checked the proofs of this work and make no statement on its correctness. Under our reading we re-computed a list of its computational sub-claims, listed in SHIFT-006 (updated in version 0.1.7). Not recomputed by us: the proof of the asymptotic step from the density A to liminf E(n)/n >= A/(1-A), the proofs of the union bound and of the jump-ahead lemma (only their arithmetic), and the bundle scripts were not run.
- Source verification: github-release-api re-read 2026-12-28 19:10 UTC; paper text (PDF and LaTeX) read 2026-12-29; Zenodo API re-read 2026-12-28 19:10 UTC (machine clock): concept 25305946 lists only records 25305947 and 25420817 (v3.0.0, 2026-12-19), no version record for v4.0.0, v4.1.0 or v4.2.0; the release notes name the concept DOI
- Notes: Same E(n) as SHIFT-002 and SHIFT-003 (under our reading both are 1/Gamma - (n+1) with n moving runners). Dated facts (UTC): Poliakova arXiv 2609.23952 v1, 2026-09-20 23:49; Silver repository commit a405661 (phased-window rules of Poliakova as files, scale lattices 81^i 25^j b and 243^i 25^j b, limits 229971/32520877 (1/141.41) and 62327835/8792137829 (1/141.06)), 2026-12-16 17:11, contained in his tag and GitHub release v2.0.0, 2026-12-16 20:28; our shifted-threshold v1.0.0 2026-12-24 20:23; our v1.1.0 (extended 9-to-8 and 19-to-17 rules, scales 3^(4i) 5^(2j) u, densities 1/191 and 9/1271, qualified, cover only) 2026-12-25 22:26; our v1.2.0 2026-12-26 00:12; this release (v4.1.0) 2026-12-27 03:34. His earlier public densities (1/141.41 and 1/141.06, v2.0.0) are dated before ours. The paper cites Poliakova in the introduction and Table 1 (title given as 'Shifted lonely runner conjecture and phased windows, 2025'; the arXiv title is 'More (shifted) runners, less loneliness', submitted 2026-09-20) and our lonely-runner-covering v1.6.0 as a separate benchmark (dated Dec 2026 there; GitHub release 2026-11-13); it does not cite our shifted-threshold repository. Detailed comparison of constructs: SILVER_READ/COMPARE.md (internal working file).

### SHIFT-006: Silver v4.1.0 shifted bundle: computational sub-claims recomputed under our reading (24 double-duty rules, Lemma 2.1 for all 68 rules, Table 2, density, cutoff, Table 3, samples)

- Status: **COMPUTED** (source date 2026-12-29)
- Statement: Our own exact re-computation (Rust, exact integer and rational arithmetic) of the computational sub-claims of the bundle of release v4.1.0, reading the paper and the bundle data files as inputs. (1) Lemma 2.1, the interval-coverage condition of the paper (for every deleted seed q and both residues k in {1,3} the exact rational intervals of the installed velocities cover [-1,1]): all 68 rules (44 baseline rows and the 24 rows 44 to 67 of rules.txt), 14,954 (q,k) checks, 0 failures; and Table 2 (thresholds T, savings g, label sets) for the 24 new rows, 24 of 24 agree. (2) Density A at the cutoffs M = 10^3, 2.5*10^4 and 10^6: exact rationals equal to the golden fractions of the bundle; reciprocal 87.953913001595... at M = 10^6; the model ceiling 87.94972512478019 at M = 450,000 equals the bundle value. The baseline seed density ALPHA was recomputed by our own implementation and equals the literal of the bundle exactly. (3) Finite cutoff numbers: nine-prime stage 975,104 coefficient terms and H = 11,137,011; scans of 36,987 and 8,094 checks; the n at which the full scan ends, 1,787,820 (as stated). (4) Table 3 (8 rows, n = 474 up to 5*10^8): totals and radii agree. (5) Sampled test of E(n) >= floor(n/88): all 100,001 consecutive n from 1,787,820 to 1,887,820 and 4,000 spread values up to 5*10^8: 0 failures (minimum margin 0 on the consecutive range). (6) Explicit covers assembled by our own builder and checked by an exact rational sweep over all t in [0,1), end to end and independent of Lemma 2.1: n = 474 (radius 1/481), 1,000, 3,000, 5,000, 10,000, 20,000, 100,000 all cover (n = 40,000 reaches 453, below floor(n/88) = 454, as the text does not claim it).
- Who: V. Bonfioli (ElVec1o) (re-computation of statements of D. H. Silver)
- Source: doi:10.5281/zenodo.25305946; https://github.com/silverdavi/lonely-runner/releases/tag/v4.1.0
- What we checked: Own Rust program, exact arithmetic, reading the author's rules.txt and data as inputs. Under our reading the sub-claims listed in the statement are reproduced. NOT recomputed by us: the proof of the asymptotic step from A to liminf E(n)/n >= A/(1-A); the proofs of the union bound and of the jump-ahead lemma (their arithmetic is recomputed, not their proofs); E(n) >= floor(n/88) for all n >= 1,787,820 is sampled only, not proved by us; 40 large baseline patterns (T > 10,000) passed Lemma 2.1 but were not brute-forced; the explicit cover at n = 5*10^8 is arithmetic only. The sub-claim of the paper's Section 6 that 473 speeds at radius 1/481 are not reached by its model: we agree that the model reaches n = 474 only (saving 6 at N = 480); other constructions were not tried. Nothing of the author's scripts was run. The code and logs of our computation are unreleased. This is a second implementation of stated computations under our reading, and carries no statement about whether the proofs in the paper are complete.
- Source verification: own computation 2026-12-29 (exact arithmetic; code and logs unreleased): the 24-rule coverage check and, in the update of version 0.1.7, the full re-computation listed in the statement
- Notes: Under our reading of Lemma 2.1 and of the recursion for the ordinary schedule as the bundle data define them. Items defined only in the bundle code (the late-label sieve and the priority order) were implemented by us and validated by exact equality with the bundle values of ALPHA and of the density at three cutoffs. Two bugs of our own code (an integer overflow in a root-count table, found because it disagreed with the paper, and a slow packing solver) were fixed before the numbers above. The 'helpers used / saving' split of Table 3 depends on tie-breaking in the packing and was compared only through totals. Wording: dated facts about our computation, 2026-12-29; this is not a proof or an independent derivation of the results of the paper.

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
- Notes: Release v4.0.0 published 2026-12-24T11:08:30Z; the monograph is dated 2026-12-24. The Zenodo record 25420817 (v3.0.0) was not read for this statement. The monograph cites earlier public work of ours (10.5281/zenodo.25549988, 1.2.1) for NP-completeness at fixed rational thresholds. Concept DOI of the Silver archive (all versions): 10.5281/zenodo.25305946; the version DOI cited in this row (25420817) is v3.0.0, as stated by the sources.

### CPLX-005: Shifted problem is NP-complete at the threshold 1/(n+1) (ours)

- Status: **PROVED-unrefereed** (source date 2026-12-24)
- Statement: With speeds and shifts in binary, deciding ML(V;s) >= 1/(n+1) is NP-complete; hard instances exist for every n >= n0 (n0 = 64 s^4 in v1.2.0); it is NP-hard to separate value exactly 1/(n+1) from values below 1/(n+1) - 1/(4(n+1)^2); two-sided gap and strict form; thresholds c/(n+1) for rational c in (255/256, 1].
- Who: V. Bonfioli (ElVec1o)
- Source: doi:10.5281/zenodo.25613690; https://github.com/ElVec1o/lonely-runner-shifted-threshold
- What we checked: Zenodo record created 2026-12-24T20:24Z (v1.0.0); we read the cited work of CPLX-004 after this release (as stated in our v1.0.2)
- Source verification: zenodo-api+http-200 2026-12-26
- Notes: Both CPLX-004 and CPLX-005 are stated here as dated facts; no ordering beyond the timestamps is asserted. Later versions: 1.0.2 = 10.5281/zenodo.25640596, 1.2.0 = 10.5281/zenodo.25643511; concept DOI 10.5281/zenodo.25613689. Nothing is claimed about the unshifted conjecture. Version 1.3.0 = 10.5281/zenodo.25694142 (2026-12-27): see CPLX-008 and CPLX-009.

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

### CPLX-008: Multiplicative-gap hardness for the shifted problem (S1) and constant-gap hardness for the unshifted problem (G1)

- Status: **PROVED-unrefereed** (source date 2026-12-27)
- Statement: Paper statements of version 1.3.0 (Section 14 and a remark on weak hardness). S1: for the weak shifted problem (speeds and shifts in binary) it is NP-hard to distinguish ML >= 1/32 from ML < 43 ln n / n, so ML cannot be approximated within a factor n/(1373 ln n) unless P = NP; promise-problem hardness (NP-hard, not NP-complete); weak hardness only (the problem is pseudo-polynomial, so no strong hardness unless P = NP). G1: constant-gap NP-hardness for the unshifted problem at thresholds a/(n+1) (constant 32 in the paper; a >= 53 in the Lean version, see CPLX-009). Related work as listed in the paper: Rossner and Seifert 1996 and Eisenbrand and Rothvoss 2009 (related only; the repository states that the maintainer read RS96 and the slides of a talk on ER09, not the full ER09 paper) and, for NP-completeness of the shifted problem at 1/N, Silver Theorem 8.1 (CPLX-004).
- Who: V. Bonfioli (ElVec1o)
- Source: doi:10.5281/zenodo.25694142; https://github.com/ElVec1o/lonely-runner-shifted-threshold
- What we checked: paper text and README of v1.3.0 read on 2026-12-28 to state this row; the proofs were not re-read; hostile AI referee passes were made on earlier forms (see the repository); no human expert has read it
- Source verification: zenodo-api 2026-12-28 (record 25694142, v1.3.0, concept 25613689); gh-api 2026-12-28 (release v1.3.0 published 2026-12-27T17:50Z; the README dates it 2026-12-28 UTC)
- Notes: Concept DOI 10.5281/zenodo.25613689 (all versions). Nothing is claimed about the unshifted conjecture itself. For NP-completeness of the shifted problem at exactly 1/N, Silver Theorem 8.1 (doi:10.5281/zenodo.25305946, release v4.0.0 of 2026-12-24 11:08 UTC) and our v1.0.0 (2026-12-24 20:23 UTC) are near-simultaneous; his repository cites our earlier archive 10.5281/zenodo.25549988; see CPLX-004 and CPLX-005. AI-produced, not read by a human expert.

### CPLX-009: Lean status of S1 and G1 (version 1.3.0)

- Status: **FORMALISED-Lean** (source date 2026-12-27)
- Statement: Lean 4, 42 added modules (GapHardness/* 15, ShiftedGap/* 26, UnaryLonelyInP). The semantic S1 and G1 theorems are existence statements and carry no hardness content. The hardness content is in G1_PT, gap_np_hard, gap_np_hard_tm and gap_np_hard_pos: the unshifted gap problem at the thresholds a/(n+1) with a >= 53 (the paper constant is 32) is promise NP-hard, not NP-complete. There is no polynomial-time map for the shifted multiplicative gap (S1) in Lean. The root lean/LRSpectrumFull.lean and the workflow ci.yml of the repository do not import or build the 42 added modules.
- Who: V. Bonfioli (ElVec1o)
- Source: doi:10.5281/zenodo.25694142; https://github.com/ElVec1o/lonely-runner-shifted-threshold
- Lean: repo lonely-runner-shifted-threshold v1.3.0 (139 Lean modules in the repository, of which 42 added in 1.3.0)
- Axioms: propext, Classical.choice, Quot.sound; no sorry, native_decide or user axiom (31 of 31 headline audits), as stated in the README of v1.3.0
- What we checked: README and paper Section 15 statements read on 2026-12-28; the CI run was not re-run for this ledger; Lean statements match the intended mathematical statements only as a reading of definitions
- Source verification: zenodo-api 2026-12-28; gh-api 2026-12-28
- Notes: CI record (dated fact): GitHub Actions run 51992010976, 2026-12-26, a clean from-scratch rebuild of the 134-module closure (31 of 31 headline audits). The run belongs to the CI helper repository ElVec1o/lrc-g1-s1-lean-ci, which is private since 2026-12-28; readers cannot open it, so the run id is a dated statement of the maintainer, not a checkable source. The public source is the released DOI record. AI-produced, not read by a human expert.

### CPLX-010: S1 decoder size experiment: greedy needle size fits a + b ln C (inconclusive on removing the log)

- Status: **COMPUTED** (source date 2026-12-29)
- Statement: Computation of the maintainer on the decoder of the multiplicative-gap hardness theorem S1 (CPLX-008): with delta = 1/(32C), gamma = 1/32 and grid G = 128C, a needle is a set of distinct speeds k_j <= Kmax with phases a_j/G (distance of a_j/G from the nearest integer at least 4C/G) such that every u in [delta, 1-delta] has some j with ||k_j u + a_j/G|| < delta. A randomised greedy (candidates sampled, every final needle verified exactly in integer arithmetic) gives J(C) needle sizes with J/C = 58.00, 66.00, 75.25, 80.33, 86.12, 95.92, 102.44, 110.58, 117.22, 126.08, 131.94 for C = 2, 3, 4, 6, 8, 12, 16, 24, 32, 48, 64 (Kmax = 256 C, log-uniform speed proposals); least-squares fit J/C = 42.7 + 21.5 ln C for C >= 16 (maximal residual 0.4). Exact dual lower bounds (weights on about 10^6 atoms, distinct speeds): J* >= about 15.5 C, flat in C (14.5 to 15.7 per C over C = 2..64). Verdict as pre-set: inconclusive on whether the logarithm in S1 can be removed: the greedy values look logarithmic, but a greedy set cover has a logarithmic tail by itself, the greedy sizes are not converged (6 to 8 percent lower per factor 4 in the number of candidates), and the lower bound does not show a log.
- Who: V. Bonfioli (ElVec1o), computed by the maintainer's seats; data not yet published
- Source: https://github.com/ElVec1o/lonely-runner-status-ledger
- What we checked: Own Rust programs; upper bounds are exact (each needle verified in integers, blockwise), lower bounds are exact integer dual certificates for three weightings only; the controls rerun the decoder check of the S1 paper for C = 2, 3 (last steps 257 and 446 against 262 and 446 logged earlier, a tie-breaking difference). Not computed: an optimal needle, any other weighting. Nothing here is a theorem about the true minimal size J*(C), and nothing says that the log is needed or not needed. The code and data are unreleased.
- Source verification: own computation 2026-12-29
- Notes: Tied to CPLX-008: the decoder size enters the constant 43 ln n / n there. The runs used Kmax = 256 C; with Kmax = 64 C the greedy exhausted all speeds for C >= 4, which is a statement about this greedy.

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
- Lean: repo covering-at-infinity v1.0.1 (latest version 1.0.3 = 10.5281/zenodo.25740439)
- Axioms: standard axioms expected per README; not re-run for this ledger
- What we checked: definitions are the basis of COVER-003 and COVER-004
- Source verification: zenodo-api+http-200 2026-12-26
- Notes: Concept DOI 10.5281/zenodo.24953579. Version 1.0.0 of this record is dated 2026-12-08 (Zenodo 10.5281/zenodo.24953580). The manuscript also contains a finiteness criterion for N_d (Theorem E: given N_{d-1} finite, N_d is finite if and only if the conjecture holds at the level 1/(d+2) and every tight tuple satisfies an order condition), the obstruction (Theorem L) and an explicit bound after a finite check (Theorem Eeff); these are written proofs, not in Lean. A criterion of the same form with a different hypothesis is stated in COVER-006 (record dated 2026-12-02), and a related claim in COVER-007; version 1.0.3 (2026-12-29) cites and compares COVER-006, versions 1.0.0 to 1.0.2 did not; COVER-007 is not cited.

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

### COVER-006: Finite test for uniform lonely time, boundary phase orders (Henriksson)

- Status: **CLAIMED-unverified** (source date 2026-12-02)
- Statement: Theorem 1 of the record: fix m >= 2 moving speeds and assume the Lonely Runner Conjecture for every number of moving speeds up to m-1. A uniform time N(n)/min v_i, for all distinct positive real speeds (Rifford's question), exists in dimension m if and only if (i) every primitive positive distinct integer vector reaches the lonely box and (ii) at every tight integer vector every ordering of the indices passes a boundary-phase order test. For m >= 3 the author states that (i) and (ii) are decided by finitely many rational calculations using Theorem 11.1(i) of arXiv:2610.40694, and a computable (existence-algorithm) bound for N(n) after the tests pass. Exhaustive run reported: m = 3 only (cutoff 36, 3,012 strict cases, one tight triple (1,2,3)); a partial census for two to five speeds with largest speed at most 12.
- Who: A. Henriksson
- Source: doi:10.5281/zenodo.24752118; https://zenodo.org/records/24752118
- What we checked: Text read in full on 2026-12-29 (four pages). No statement on correctness. The decidability part depends on Theorem 11.1(i) of arXiv:2610.40694 in the form quoted, which we did not check; the program in the archive of the record was not downloaded or run. Under our reading the criterion of this record and Theorems L and E of COVER-002 have the same form (order test at the finitely many boundary phases of a tight tuple; perturbation with divergent time if an ordering fails). Arithmetic from the stated cutoff |a|^2 < kappa_m m(m+1)/2 with kappa_m = (m(m-1))^(m-2): 36 (m = 3), 1,440 (m = 4), 120,000 (m = 5), about 3.7e9 (m = 7). No dimension beyond m = 3 is carried out in the paper.
- Source verification: zenodo-api 2026-12-29; text read 2026-12-29
- Notes: Record created and published 2026-12-02; concept DOI 10.5281/zenodo.24752117; the paper is labelled a v1 AI-generated draft requiring independent review, and credits a model named GPT-6.2 Astra for the main AI contributions. COVER-002 (record dated 2026-12-08) states a finiteness criterion of the same form with the hypothesis that N_{d-1} is finite (Theorem E), an explicit bound after a finite check (Theorem Eeff) and the obstruction (Theorem L); COVER-002 cites this record from version 1.0.3 (2026-12-29) on, and this record does not cite COVER-002. The hypotheses differ: this record assumes the conjecture for fewer speeds only. The repository of COVER-007 cites 24752117.

### COVER-007: Finiteness of the worst lonely lap time is decidable, bound exp(exp(O(k log k))) (Dubats, claim W50A)

- Status: **CLAIMED-unverified** (source date 2026-12-22)
- Statement: Entry THM_W50A_DECIDE of the author's claims file (status label in the file: PROVED_UNAUDITED): for each fixed k >= 2 at radius 1/(k+1), finiteness of the supremum of the earliest lonely time, in laps of the slowest speed, over distinct positive integer speeds is decidable by a finite rational procedure, and whenever it is finite it is at most an explicit U_k, at most exp(exp(O(k log k))); the file lists the growth of this supremum with k as open. Proof in the file blueprint.md of the same folder, paper level, no Lean files for this entry seen.
- Who: Dubats (GitHub account manthedan)
- Source: https://github.com/manthedan/lonely-runner
- What we checked: Claims file lines and the repository status notes read on 2026-12-29; the proof (blueprint.md) was not read or checked; nothing computed by us. The entry does not prove finiteness for any further k, as its own text states.
- Source verification: github-api 2026-12-29; commits of the folder native/replays/wave50_astra
- Notes: Date is that of the only commit touching the folder native/replays/wave50_astra (64ce734, 2026-12-22T01:25Z). The repository's status file cites our record 10.5281/zenodo.24953580 (COVER-002) and the record 10.5281/zenodo.24752117 (COVER-006) as overlapping with this criterion, and states that it did not assess novelty. The quantity S_k of WORST-001 and the quantity here are related to Rifford's N_d as described there; we did not compare definitions line by line.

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
- Notes: v1.0.1; v1.0.0 = 10.5281/zenodo.24531020 (2026-11-25); concept DOI 10.5281/zenodo.24531019. Records with statements of the same form for part of the content, dated and not checked by us in full: H. Zhang, 10.5281/zenodo.25458894 (2026-12-21; SPEED-012) and Drillable, 10.5281/zenodo.25701835 (2026-12-28; SPEED-013). Neither lists this record among its references. Related sources: Goddyn-Wong, Kravitz (2021), Fan-Sun (arXiv:2306.10417) and Y. Zhang (arXiv:2608.13599). Clarification (2027-01-02): the statement recorded here concerns Kravitz's original spectrum statement. A separate statement, Conjecture 1.5 of Giri and Kravitz (D(S(n)) = S(n-1), as described in the GitHub issue), is the subject of formal-conjectures issue 13235 and pull request 13236 (open, 2026-12-30, as stated there: cases n = 2, 3); it is a different statement and is not treated in this row.

### SPEED-011: Counterexamples to Kravitz's original spectrum statement

- Status: **PROVED-unrefereed** (source date 2026-09-03)
- Statement: For n = 4 there are values with q different from np+1 below 1/n; Cordella studies the six-speed analogue and proves that all but finitely many six-speed tuples with ML < 1/6 have ML = (P-1)/(6P).
- Who: F. Cordella (and Fan and Sun, as cited there)
- Source: https://arxiv.org/abs/2609.03444
- What we checked: our Lean statement cor_6_2_odd_den (SPEED-004) addresses the odd-denominator part
- Source verification: arxiv-abs 2026-12-26
- Notes: The Fan-Sun primary source was not located in this run (UNVERIFIED); it is named in the abstract of 2609.03444. Clarification (2027-01-02): the statement recorded here concerns Kravitz's original spectrum statement. A separate statement, Conjecture 1.5 of Giri and Kravitz (D(S(n)) = S(n-1), as described in the GitHub issue), is the subject of formal-conjectures issue 13235 and pull request 13236 (open, 2026-12-30, as stated there: cases n = 2, 3); it is a different statement and is not treated in this row.

### SPEED-012: Primorial thresholds for one-speed replacements (H. Zhang)

- Status: **CLAIMED-unverified** (source date 2026-12-21)
- Statement: Replace one speed in {1,...,n} by an integer w > n; when the maximum loneliness is s/d < 1/n in lowest terms put k = d - ns. For every k >= 2 the least dimension n admitting deviation k in this family is one plus the product of all primes up to 2k (with a unique minimising pair); in that dimension a single deletion realises every deviation from 1 to k by varying the inserted speed; exact formula for upper-half deletions (Prop 2: with V = ({1..n} minus r) with w, 2r > n, h = n-r, b the least integer above h coprime to r: ML = 1/r if r does not divide w, and max{1/(n+1), q/(qr+b)} if w = qr); exactly thirteen lower-half exceptions below 1/n (n <= 13); natural density of dimensions with deviation k equal to 1/P(2k) + [k odd]/P(3k) + O(e^(-(4+o(1))k)).
- Who: H. Zhang (Haoqin Zhang)
- Source: doi:10.5281/zenodo.25458894; https://zenodo.org/records/25458894
- What we checked: Proofs not checked by us. Computed by us with an exact integer program (not published), n = number of speeds: the 13 triples of Table 1 and five entries of Table 2 are correct; formula (2) for n = 7, 31 (j = 1,2,3) and 211 (j = 1,...,5) correct (10 instances); the formula of Prop 2 against exact ML for all n = 4,...,45, r > n/2, q = 2,...,10 (4,725 sets): 0 mismatches; exhaustive lower half for n = 3,...,13 with w <= 8n gives exactly the thirteen listed triples, and for n = 14,...,26 with w <= 8n (18,417 sets) none below 1/n (the bound 8n is a test bound, not a proof); the least dimension for k = 2,...,6 from eq. (7) with n <= 3000 is n = 7, 31, 211, 211, 2311. Not checked: Prop 3 for n >= 37, minimality for large k, the density theorem.
- Source verification: zenodo-api 2026-12-29; text read 2026-12-29
- Notes: Record created 2026-12-20, publication date 2026-12-21; unrefereed; Codex and DeepSeek assistance stated in the record. Dated relation to our record 10.5281/zenodo.24531020 (SPEED-010, version 1.0.0, 2026-11-25): the value formula for upper-half replacements is stated in both (our Theorem 1.1, in Lean; for n >= 14 the lower-half statement is our Theorem 1.4; the exceptions for n < 14 are in our computed catalogue SPEC-001); the reference list of this record does not contain our record. Credit for what is in this record and not in ours as far as we read: the minimal dimension n = P(2k)+1 and uniqueness of the minimising pair, all deviations 1,...,k in one dimension, the density formula, and a paper proof of the thirteen-set list.

### SPEED-013: Primorial spectral gaps, Zhang Question 5.1, barely lonely runners (Drillable)

- Status: **CLAIMED-unverified** (source date 2026-12-28)
- Statement: Zenodo description (Lean 4.34.0 theorems named in the record): (Thm 1) for odd n >= 5, m = n-1, c the least integer >= 2 coprime to m, V = ({1..n} minus m) with km is tight for 2 <= k <= floor(c/2) and has ML = k/(kn+c-k) for floor(c/2) < k < c, so every gap occurs; (Thm 2) a dual modification family with exact loneliness on a guarded domain, an even-n family and two sporadic octuples (also in arXiv:2610.40694); (Thm 3) for n >= 14, 1 <= r <= n/2 and any w > n the set has ML >= 1/n, and for 4 <= n <= 13 exactly 12 sets with ML < 1/n; (Thms 4, 5) partial answers to a converse of the Goddyn-Wong criterion under window hypotheses; (Thm 6) a (1/2) n ln n envelope for tight sets; census of 45 further barely lonely sets for n = 9,...,21 by Python scans.
- Who: Drillable (GitHub organisation drillablehq)
- Source: doi:10.5281/zenodo.25701835; https://zenodo.org/records/25701835
- What we checked: Not checked by us as a whole. Exact integer computations by us: Thm 1 for every odd n = 5,...,61 and every k = 2,...,c-1 (53 sets): 0 mismatches; Thm 2 under the hypotheses as we transcribed them (102 instances) and the two octuples {1,2,3,4,5,7,18,40} (ML 5/41) and {1,2,3,4,5,7,18,80} (ML 10/81): correct. The Lean file PrimorialBarelyLonely.lean (3,940 lines) was read for statements only and not compiled; a text search for sorry, admit, axiom, native_decide, unsafe and ofReduceBool found no hit in code. Under our reading Thm 3 for 4 <= n <= 13 (twelve sets) has no Lean theorem in the file, and the Lean statement named for Thm 6, thm6_peak_n211_lt_one, is the numeric inequality 272^5 < 211*100^5 with its powers. Thm 4 to 6 and the census were not checked.
- Source verification: zenodo-api 2026-12-29; record page and Lean statements read 2026-12-29
- Notes: Record created 2026-12-28 (version 1.1.0). Dated relation to our record 10.5281/zenodo.24531020 (SPEED-010, version 1.0.0, 2026-11-25): Thm 1 is the case r = n-1 of our Theorem 1.1 (and of SPEED-012, Prop 2), and Thm 3 for n >= 14 is our Theorem 1.4 (n >= 14, r <= n/2, w > n gives ML >= 1/n); the reference list of this record contains neither our record nor SPEED-012 (the Zenodo description says the work is calibrated against SPEED-012). Credit for what is in this record and not in ours as far as we read: the dual-modification family, the two-entry results, the census and the partial answers to the converse question.

### SPEED-014: Conditional classification of nine and ten speeds below 1/9 and 1/10 (Ogris)

- Status: **CLAIMED-unverified** (source date 2026-12-28)
- Statement: Repository README: for nine speeds, the primitive tuples with ML < 1/9 are one consecutive infinite family and seven sporadic tuples (maximum squared norm 3742), by a computer-assisted covering-by-prime-trees argument in C++ (42 prime trees) that needs an eight-speed gap lemma proved separately; for ten speeds, below 1/10, one consecutive family and three sporadic tuples, each with ML = 3/31, conditional on the nine-speed result and the computational reductions. Partial Lean 4 files give exact values of the sporadic tuples and the consecutive families and finite candidate lists; the README states that they do not establish completeness of the candidate lists.
- Who: Ogris (GitHub account ThisisSteveO82)
- Source: https://github.com/ThisisSteveO82/lonely-runner-spectrum-verification
- What we checked: README and issue text read on 2026-12-29; no tuple was recomputed by us (no explicit tuples on the pages read); Lean files not read or built. The README states an axiom audit of 524 declarations with no sorryAx; not rechecked.
- Source verification: github-api 2026-12-29
- Notes: Repository created 2026-12-28 (initial commit 2026-12-28T06:30Z). The nine-speed claim was posted on 2026-12-25 as issue 2917 of the repository 1337isnot1337/solved-conjectures, label Backlog, with no maintainer reply visible on 2026-12-29. The README states ChatGPT assistance, work in progress, not peer reviewed, and credits the modular method to Cinna Davis. Tight classes for these numbers of speeds are also the subject of SPEED-007.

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

### SPEC-002: Fixed-core spectra and exact core-uniform cutoffs 1/4 and 1/8 (Silver, claimed)

- Status: **CLAIMED-unverified** (source date 2026-12-29)
- Statement: As stated in the repository README and paper: spectra S_r(B) of families with a fixed core B, a collapse of top orders, a counterexample of value 31/102 at every depth, and exact core-uniform cutoffs 1/4 (for d = 2) and 1/8 (for d = 3). Paper "Lonely runners at equality and with shifted starts" (version 5.0.0) also states shifted bounds (CPLX and SHIFT rows) that are separate items.
- Who: D. H. Silver
- Source: doi:10.5281/zenodo.25771794; https://github.com/silverdavi/lonely-runner-spectra-palomar
- What we checked: Not checked by us. Under our reading, 2027-01-02, we read the README, the Lean statement file Challenge.lean and the paper sources of the clone; we did not compile the Lean code (stated there: 90 modules, standard axioms) and did not check any proof or computation. We make no statement on its correctness.
- Source verification: zenodo-api 2027-01-02 (version 5.0.0 created 2026-12-29); repository read 2027-01-02
- Notes: The Lean development of the fixed-core spectra is public in version v4.0.0 of the author's repository since 2026-12-24 (as stated there). The repository cites our record 10.5281/zenodo.25723084 as the one-variable fixed-base setting that it extends (read in formalization.yaml and Challenge.lean). Global spectra (SPEC-001, SPEED-010) are a different object from fixed-core spectra. Unrefereed; AI-assisted as stated by the author. Related: SHIFT-005, SHIFT-006, CHAIN-001, ZONO-001 (same paper series, concept DOI 10.5281/zenodo.25305946).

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
- Notes: Concept DOI 10.5281/zenodo.23435304. Composite 2m+1 beyond m = 126 is not covered by our Lean certificates. Statements of other authors on windows of this kind, dated and not checked by us in detail: D. H. Silver (concept DOI 10.5281/zenodo.25305946, earliest record 10.5281/zenodo.24822932 dated 2026-12-04; see CASES-008) for windows with 2K+3 prime; J. Ren (WINDOW-007, 2026-12-14) existence up to height 2.00005 N, record-page reading; W. Bettner and A. Rizzo (WINDOW-003, 2026-12-22 and 2026-12-23), a gap theorem for prime 2k+1 with k >= 8 that contains the inequality of this row in that case and cites it; R. Hovden (WINDOW-008, 2026-12-27), height 2N for every N, statements only.

### WINDOW-003: Gap theorem for speeds at most 2k when 2k+1 is prime (Bettner and Rizzo)

- Status: **CLAIMED-unverified** (source date 2026-12-23)
- Statement: For k >= 8 with p = 2k+1 prime and every k-subset V of {1,...,2k}: either V = {1,...,k} or V = 2{1,...,k} (both with ML = 1/(k+1)), or ML(V) >= 2/(2k+1). The authors state that the bound is sharp for every k (the set {1,...,k-1} with 2k added) and that for k = 5 there is an extra tight set {1,3,4,5,9}, which is why the theorem is stated for k >= 8. Composite 2k+1 is not addressed by the proof.
- Who: W. Bettner and A. Rizzo
- Source: doi:10.5281/zenodo.25582774; https://zenodo.org/records/25582774
- What we checked: Proof not checked by us. The authors state that 321 values of k with 8 <= k <= 1095 are decided by SAT solvers without proof certificates, and that no Lean sources exist for this paper. Computed by us (exact integer program, not published): all subsets V of {1,...,2N} with |V| = N-1 and gcd(V) = 1 for N = 2,...,15 (N = k+1), ML(V) as the maximum over t = a/(u+v), u <= v in V, exact fractions. For the cases with 2k+1 prime that were reached with k >= 8 (k = 8, 9, 11, 14) the only set with ML = 1/(k+1) is {1,...,k}, and the least ML above 1/(k+1) is 2/(2k+1) (k = 8: {1,2,3,4,5,7,8,12}; k = 9: {1,...,7,9,16}; k = 11: {1,4,6,7,9,10,11,13,16,17,19}; k = 14: {1,...,11,13,14,24}). For k = 5 the extra tight set {1,3,4,5,9} occurs as they state. For composite 2k+1 (information only): k = 4 extra tight set {1,3,4,7}; k = 7 extra tight sets {1,2,3,4,5,7,12} and {1,4,5,6,7,11,13}; k = 13 extra tight set {1,...,11,13,24}; in every row N = 3,...,15 the least ML above 1/(k+1) is 2/(2k+1). Sets with gcd > 1 were not enumerated.
- Source verification: zenodo-api 2026-12-29; text of v1.1 read 2026-12-29
- Notes: Version 1.1 dated 2026-12-23; version 1.0 = 10.5281/zenodo.25545875 dated 2026-12-22; concept DOI 10.5281/zenodo.25545874. The paper cites our record 10.5281/zenodo.23435305 (Theorem D, Lean declaration dense_floor_of_prime; see WINDOW-002) for the inequality ML >= 1/(k+1) in this range. The gap 2/(2k+1) and the list of tight sets for prime 2k+1 are statements of these authors and go beyond WINDOW-002. Companion records: WINDOW-004, WINDOW-005, WINDOW-006. Unrefereed and AI-assisted as stated by the authors.

### WINDOW-004: Speeds up to 3k+2 when 2k+1 is prime (Bettner and Rizzo)

- Status: **CLAIMED-unverified** (source date 2026-12-24)
- Statement: For k >= 3 with 2k+1 prime, every k-subset of {1,...,3k+2} that does not contain 2k+1 has ML >= 1/(k+1). The authors give an elementary proof with 18 explicit times and state a Lean 4 verification for every k (file SpeedsUpTo3kPlus2.lean in the record). They state that the case of speeds at most 2k (WINDOW-002) is contained in it for k >= 3.
- Who: W. Bettner and A. Rizzo
- Source: doi:10.5281/zenodo.25588808; https://zenodo.org/records/25588808
- What we checked: Not checked by us: the proof and the Lean files were not read or built, and the correspondence between the Lean statement and the stated theorem is not established by us. Our exact enumeration (WINDOW-003) covers only subsets of {1,...,2k+2}.
- Source verification: zenodo-api 2026-12-29; record text read 2026-12-29
- Notes: Version 1.2 dated 2026-12-24 (record 25588808; concept DOI 10.5281/zenodo.25549255). The paper cites our record 10.5281/zenodo.23435305 (WINDOW-002). The authors state that the statement had public traces before this record, including a note of their own dated 14 December 2026 (not read by us). A companion statement with 2k+3 prime is made by D. H. Silver (concept DOI 10.5281/zenodo.25305946; see CASES-008), as we read his README; not compared by us.

### WINDOW-005: Fully dense sets with speeds at most 2k+2 (Bettner and Rizzo)

- Status: **CLAIMED-unverified** (source date 2026-12-24)
- Statement: For k >= 6, every k-subset V of {1,...,2k+2} that contains every integer at most k/3 and no integer in the interval (k/3, k/2] has ML(V) >= 2/(2k+1). The proof is computer-assisted (SAT for 6 <= k <= 130, an exact bound for 118 <= k <= 16000, explicit prime results beyond, as stated by the authors); the authors state it is not formalised. Sets meeting (k/3, k/2] in part, or missing speeds at most k/3, are not treated.
- Who: W. Bettner and A. Rizzo
- Source: doi:10.5281/zenodo.25588888; https://zenodo.org/records/25588888
- What we checked: Not checked by us. Not tested as a separate statement. Consistency only: in our exact enumeration of gcd-1 k-subsets of {1,...,2k+2} for k = 2,...,14 (WINDOW-003) no ML value strictly between 1/(k+1) and 2/(2k+1) occurs; sets with gcd > 1 were not enumerated.
- Source verification: zenodo-api 2026-12-29; record text read 2026-12-29
- Notes: Version 1.0 dated 2026-12-24; concept DOI 10.5281/zenodo.25588887. The reference list does not contain our record (grep of the text on 2026-12-29).

### WINDOW-006: Sets that contain the slow half; doubling sets (Bettner and Rizzo)

- Status: **CLAIMED-unverified** (source date 2026-12-24)
- Statement: Theorem 12 of the record: for k >= 4, every k-subset of {1,...,2k+2} containing 1,...,floor(k/2) is {1,...,k}, or one of the doubling sets ({1,...,k} minus S) together with 2S for S in an explicitly described admissible family (these have ML = 1/(k+1) or 2/(2k+1)), or has ML >= 1/k. The authors state exact enumeration for k <= 25 and Lean 4 files for all k (SlowHalf.lean). Section 5 reduces the gap theorem for all k >= 14 and composite 2k+1 to a combinatorial Conjecture S (checked by SAT for 14 <= k <= 60 as stated).
- Who: W. Bettner and A. Rizzo
- Source: doi:10.5281/zenodo.25588819; https://zenodo.org/records/25588819
- What we checked: Not checked by us: proofs and Lean files not read or built. Consistency: in our exact enumeration (WINDOW-003, k <= 14) the doubling sets with S = {6} at k = 7 and S = {12} at k = 13 occur as tight sets, as the admissible family predicts.
- Source verification: zenodo-api 2026-12-29; record text read 2026-12-29
- Notes: Version 2.2 dated 2026-12-24 (record 25588819; version 1.0 = 25546204; concept DOI 10.5281/zenodo.25546203). The paper cites our one-entry record 10.5281/zenodo.24531020 (SPEED-010) for exact one-speed values.

### WINDOW-007: Quantitative bounds and local spectra (Ren), record-page reading

- Status: **CLAIMED-unverified** (source date 2026-12-14)
- Statement: Zenodo description: for every N >= 2 the report establishes the conjectured distance 1/N for n = N-1 distinct positive integer speeds and one stationary runner when the maximum speed after division by the common gcd is at most 2.00005 N; without a height bound, for every n >= 2 the proportion of times at which all distances exceed 0.504/n is greater than 10^-18; further local-spectrum statements near a dilated initial progression. 399-page report with 22 related studies.
- Who: J. Ren
- Source: doi:10.5281/zenodo.25183000; https://zenodo.org/records/25183000
- What we checked: Only the Zenodo record page (description and file list) was read on 2026-12-29; the report itself (PDF and TeX) was not opened, so theorem numbers, hypotheses and the exact range of the 2.00005 N statement are page-level only. Nothing was computed by us. The authors of WINDOW-003 describe part of this work (the two-value statement for values below 1/N) as holding for sufficiently large N with no explicit bound; we have not checked that description.
- Source verification: zenodo-api 2026-12-29; record page text read 2026-12-29
- Notes: Version 1.1 dated 2026-12-14 (statements unchanged from version 1.0 per the record); concept DOI 10.5281/zenodo.25182999. The record states that the work has not undergone external peer review or formal verification, and that it was developed with AI assistance.

### WINDOW-008: Equality at twice the runner count: classification for every N (Hovden, Lonely Runner VIII, statements only)

- Status: **CLAIMED-unverified** (source date 2026-12-27)
- Statement: For N = k+1 runners, lists of positive integers (repetition of relative speed magnitudes allowed) with maximum speed at most 2N = 2k+2 have a lonely time. Classification (every N >= 2, gcd 1, V a subset of {1,...,2N} with |V| = N-1): ML(V) = 1/N exactly for the sets ({1,...,N-1} minus D) together with 2D, with D in an explicit admissible family (2d >= N and gcd(d,f) > 1 for all f with N-d <= f < 2(N-d)), and for three further sets (N = 5: {1,3,4,7}; N = 6: {1,3,4,5,9}; N = 8: {1,4,5,6,7,11,13}); every other list attains at least 1/N + 1/(4N^2). Several statements for prime-related conditions on N and a large-N range are also listed. Three-page edition: statements, novelty note and verification scope only; the proofs are reserved for a later edition and no Lean sources are in the record.
- Who: R. Hovden
- Source: doi:10.5281/zenodo.25676425; https://zenodo.org/records/25676425
- What we checked: Statements only; proofs and Lean sources are withheld, so nothing about them was checked. Computed by us (exact integer program, not published): all subsets V of {1,...,2N} with |V| = N-1 and gcd(V) = 1 for N = 2,...,15; ML as the maximum over t = a/(u+v), u <= v in V. Results: 0 sets with ML < 1/N; the sets with ML = 1/N are exactly those of the stated classification (N = 5: {1,2,3,4} and {1,3,4,7}; N = 6: {1,...,5} and {1,3,4,5,9}; N = 8: {1,...,7}, {1,4,5,6,7,11,13} and {1,2,3,4,5,7,12}; N = 14: {1,...,13} and {1,...,11,13,24}; N = 2, 3, 4, 7, 9,...,13 and 15: {1,...,N-1} only), 0 mismatches for each N; no set with 1/N < ML < 1/N + 1/(4N^2); for N = 3,...,15 the least ML above 1/N is 2/(2N-1). Update 2027-01-02: the exact enumeration was extended to every gcd (gcd 1 and gcd > 1) and every N = 2,...,40 (see WINDOW-010: N = 2..37 with two independent implementations, N = 38..40 with one); the list of sets with ML = 1/N equals, for every N = 2,...,40, the list given by the printed rule of this record (doubling sets with admissible D, the three sporadic sets, and the dilates gR), 0 mismatches, and no ML value lies strictly between 1/N and 2/(2N-1). Lists with a repeated magnitude were checked through their supports for N = 3,...,14 (every support of size 1..N-2 has ML at least 2/(2N-1)). N > 40 was not enumerated.
- Source verification: zenodo-api 2026-12-29; record text read 2026-12-29
- Notes: Edition v0.5.0 (stripped) dated 2026-12-27; concept DOI 10.5281/zenodo.25676424. The record states that human review has been cursory, that no proof has been validated by a human, and that Codex and Claude assisted. Its reference list (read in full on 2026-12-29) does not contain our records. Related statement of height 2N with 2N+1 prime: WINDOW-002 and WINDOW-003. The full edition of this record (manuscript with proofs and a Lean archive, Zenodo 25844959, 2027-01-01) is row WINDOW-009.

### WINDOW-009: Equality at twice the runner count, full edition with proofs and Lean archive (Hovden, Lonely Runner VIII)

- Status: **CLAIMED-unverified** (source date 2027-01-01)
- Statement: As stated: for every N >= 2, every list of N-1 positive integers (repetition allowed) of height at most 2N has a lonely time; classification of ML = 1/N for gcd 1 (doubling sets (R minus D) union 2D with D admissible, and three sporadic sets for N = 5, 6, 8), the dilates gR for g >= 2 with g(N-1) <= 2N; every other list has ML at least 1/N + 1/(4N^2). Also as stated: height at most 3k/2 (elementary), prime tests, and the structure for N >= 3461. The proof is organised by ranges (rational tests to N = 53, enumeration to 64, SAT certificates to 1000, prime and block tests, order certificates to 2^64, a composite-denominator argument from 2^63) and uses Theorem 1 of the author's Paper II. Verification section as stated: Lean 4.37.1 with Mathlib, 621 modules, headline declarations Ray.VIII.primitive, Ray.VIII.all_lists, Ray.VIII.bounded_list, Ray.VIII.tao.
- Who: R. Hovden
- Source: doi:10.5281/zenodo.25844959; https://zenodo.org/records/25844959
- What we checked: Under our reading, 2027-01-02: (1) the printed statements (Theorem 7, Corollary 8, Section on verification) were read in the PDF of the record. (2) The Lean archive (184,513,986 bytes, md5 equal to the record checksum) was downloaded and only its statements and files were read: toolchain leanprover/lean4:v4.37.1; 621 lines in checks/modules.txt; no lakefile in the archive (custom replay.py); a static text scan found 0 occurrences of sorry, axiom, native_decide, unsafe, implemented_by, opaque, extern and #eval; decide +kernel appears in 102 files; set_option maxHeartbeats 0 appears in about 515 files; 15 files read trace data files at elaboration and add the resulting theorems with addDecl (kernel-checked). The headline declarations are theorems whose hypotheses are only the bounds shown (Ray.VIII.tao: 1 <= k and the height cap; Ray.VIII.primitive: 2 <= N). The archive's own transcript (checks/scope.txt, not reproduced by us) lists propext, Classical.choice, Quot.sound for the listed declarations. We built nothing, ran no Lean, replayed nothing, and did not compare the Lean definitions of admissible doubling with the printed ones beyond reading them. (3) The author states that human review has been cursory, that no human has validated the proofs, and that the correspondence between formal and printed arguments remains to be reviewed; he credits Codex and Claude. (4) Numerical content: our own exact enumeration (WINDOW-010) reproduces the printed equality list for N = 2,...,40. We have not checked any proof.
- Source verification: zenodo-api 2027-01-02 (record created 2027-01-01, metadata publication date 2026-12-27, version v0.5.0-full); PDF and archive read 2027-01-02
- Notes: Manuscript dated 2026-12-26; the statements-only edition is WINDOW-008 (10.5281/zenodo.25676425, 2026-12-27). Dated relation to our records, under our reading: Theorem D (WINDOW-002; public DOI 2026-10-17) and our Lean table for every m <= 126 (2026-11-09) concern the slice of height 2k of the printed Corollary 8 and are earlier special cases of it; the height 2k+2 classification for every N, and the composite case for all N, are stated in this record (statement edition 2026-12-27, full edition 2027-01-01). The record credits Ren (WINDOW-007) for a height-slightly-above-2N existence statement of 2026-12-14. The reference list of the record does not contain our records (read 2027-01-02). The 1/N + 1/(4N^2) gap is claimed only inside height 2N; under our reading it does not conflict with the unrestricted-height statements of the ledger. Bettner and Rizzo records of 2027-01-01 (10.5281/zenodo.25856943 and 10.5281/zenodo.25870098, record pages only, not in this ledger) cite this classification. Concept DOI not recorded. AI-assisted as stated by the author (Codex and Claude).

### WINDOW-010: Exact enumeration for height 2N, N = 2..40: the lists with ML = 1/N (ours)

- Status: **COMPUTED** (source date 2027-01-02)
- Statement: For every N = 2,...,40: the subsets V of {1,...,2N} with |V| = N-1 (every gcd) and ML(V) < 2/(2N-1) are exactly the lists with ML = 1/N given by the printed rule of WINDOW-009 (sets (R minus D) union 2D with D admissible: 2d >= N and gcd(d,f) > 1 for all N-d <= f < 2(N-d); the sporadic sets {1,3,4,7} (N=5), {1,3,4,5,9} (N=6), {1,4,5,6,7,11,13} (N=8); and the dilates gR with g >= 2, g(N-1) <= 2N). No ML value lies in the open interval (1/N, 2/(2N-1)); the value 2/(2N-1) is attained (for N = 31..40 by the set {1,...,N-2, 2N-2}). The counts of surviving sets per N (gcd 1 and gcd greater than 1 separately), node counts, timings and the second-level counts are in the data file reports/window_N2_40_table.tsv of this repository, described in reports/window_N2_40_README.md; for example 4 sets at N = 2 and N = 8, 3 sets at N = 3, 5, 6, 14, 20, 26, 32, 33 and 38, and 2 sets at N = 4, 7 and 9.
- Who: V. Bonfioli (ElVec1o)
- Source: https://github.com/ElVec1o/lonely-runner-status-ledger
- What we checked: Exact integer branching search in Rust over hitting sets of bad times. Lemma used (proof sketch written by us, not Lean): the maximum of min over v of the distance of vt to the nearest integer is attained at some t = a/q in lowest terms with q dividing u+v for some u <= v in V, so q <= 4N for V in [1,2N]. The lemma was checked against dense rational grids for 90,000 random sets (N = 2..10), 0 differences. Two independent implementations (the second written without copying the code of the other) give identical survivor lists for N = 2,...,37; for N = 38, 39, 40 only one implementation finished (the second was stopped on purpose; partial checkpoints only, no claim from them). Controls: survivor lists of both implementations equal a brute-force enumeration of all C(2N,N-1) subsets for N = 2..12; removing candidate times of chosen denominator classes produces false survivors in all 20 configurations tried, and the control counter detects every one (the test is sensitive); threshold exactly 1/N gives 0 survivors for N = 2..36; certificate files (search tree) for N = 2..24 pass an independent checker that recomputes the bad sets from the definition. Repeated magnitudes: checked through supports for N = 3..14 only. The program source and the certificate files are not yet published and the computation is not in Lean; the table of 39 rows (no certificates, no lists of sets) is public as reports/window_N2_40_table.tsv. N > 40 was not enumerated and nothing is claimed for it.
- Source verification: local exact-Rust computation 2027-01-02; table of 39 rows (N = 2..40) published as reports/window_N2_40_table.tsv on 2027-01-02, copied unchanged from the maintainer local results file
- Notes: Supersedes the range N = 2..15 of the computation recorded in WINDOW-008. It is a computation of ours on the printed rule of WINDOW-009, and not a check of any proof. Written with AI assistance (Claude); no human expert has read the code.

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
- Notes: Date is the date of the author's Lean push per our records (the manuscript is in the repository history from 2026-12-23). Open items stated by the author: formalisation of S_6 <= 55/42, finiteness of S_k for k >= 6. These are dated facts; no ordering is asserted. Our own related statements: WORST-002, WORST-003, WORST-004.

### WORST-002: S_6 <= 55/42 in Lean (our public replay record)

- Status: **FORMALISED-Lean** (source date 2026-12-27)
- Statement: Lean 4 theorem dubatsS_six_le_55_42 : Bridge.dubatsS 6 <= 55/42 (module LRSpectrumFull.Delta5.WorstTime.S6.Final6All), and with it worstTime 5 (1/7) <= 55/42, composed from the N_5 = 2 certificate layer (COVER-003) and ten unit statements and nineteen slab statements checked by kernel decision (139,100,580 certificates). Bridge.dubatsS k is worstTime (k-1) (1/(k+1)). Under our reading dubatsS 6 is the quantity written S_6 in WORST-001 (Dubats' sequence S_k; S_k is our T_(k-1)), and 55/42 is the value stated there; the identification is a reading of definitions, not a Lean statement, and our definitions were not compared by running his repository. Upper bound only: the lower bound S_6 >= 55/42 is not part of this record.
- Who: V. Bonfioli (ElVec1o)
- Source: doi:10.5281/zenodo.25698706; https://github.com/ElVec1o/lrc-s6-worst-time-lean
- Lean: repo ElVec1o/lrc-s6-worst-time-lean v1.0.0 (release 2026-12-27T21:33Z, DOI 10.5281/zenodo.25698706, concept DOI 10.5281/zenodo.25698705); CI record (dated facts): GitHub Actions run 52133330508 (final-only mode, final job green, completed 2026-12-27) reusing the shard artifacts of run 52095637601, in the CI helper repository ElVec1o/lrc-s6-lean-replay, which is private since 2026-12-28
- Axioms: propext, Classical.choice, Quot.sound (axiom sweep over 335 constants of the S6 modules: 0 offenders; manifest check of 17,497 modules, 23,649,448,384 olean bytes, 0 problems; 60.2 job-hours of CI)
- What we checked: CI record and the repository README read on 2026-12-28; the Lean sources were not re-read line by line for this row; not refereed; not peer reviewed. Not covered, as stated in the repository: (1) the N_5 layer (4,386 modules RiffordN5.*) was not recompiled in this replay but taken from the artifacts of the public run 48360829743 of ElVec1o/rifford-n5-lean (only RiffordN5.Final was compiled here); (2) the equality of Bridge.dubatsS with Dubats' S_6 is a definition-level reading; (3) the Rust generators of the statement files and of the data modules S6/DataU.lean and S6/DataS.lean were reviewed by working sessions (Claude models), not by Lean; (4) the lower bound S_6 >= 55/42 is not part of the record; (5) the statement matches the intended mathematical statement only as a reading of our own definitions
- Source verification: zenodo-api 2026-12-28 (record 25698706, v1.0.0); gh-api 2026-12-28 (release tag v1.0.0)
- Notes: This row replaces the 0.1.2 version of WORST-002, whose source was the CI helper repository lrc-s6-lean-replay (now private, see README); the dated CI facts are kept. The full run 52095637601 built all shards; its own final job failed on a missing open line in Final6All, which the final-only run corrected. The S_6 record (this row, DOI 10.5281/zenodo.25698706) and the S_7 record (WORST-004, DOI 10.5281/zenodo.25724702) are the two replay records of the same method: kernel replay of machine statements on GitHub Actions. AI-produced, not read by a human expert. Credit: the sequence S_k and the value S_6 = 55/42 are Dubats' (WORST-001).

### WORST-003: S_6 <= 13/7 and S_7 <= 15/8 in Lean, composed from released N_5 and N_6

- Status: **FORMALISED-Lean** (source date 2026-12-27)
- Statement: Lean 4 theorems worstTime_five_le : worstTime 5 (1/7) <= 13/7, dubatsS_six_le : dubatsS 6 <= 13/7, worstTime_six_le : worstTime 6 (1/8) <= 15/8 and dubatsS_seven_le : dubatsS 7 <= 15/8, obtained from riffordN 5 = 2 and riffordN 6 = 2 (COVER-003, COVER-004) by a bridge theorem. These are upper bounds only.
- Who: V. Bonfioli (ElVec1o)
- Source: https://github.com/ElVec1o/rifford-n6
- Lean: bridge modules in the private CI helper repository ElVec1o/lrc-bridge-n6-ci (not public, no release); GitHub Actions run 52002935388 (56 jobs green, including both certificate chains; its last job, bridge, failed on a plumbing error in an archive-unpacking step) and bridge-only run 52076445449 (green); closure of 9,024 modules
- Axioms: propext, Classical.choice, Quot.sound (axiom sweeps over 1,108,161 constants on the N_5 side and 1,057 on the N_6 side: all pass; scan for sorry, native_decide and axiom declarations passes)
- What we checked: CI record read from the run reports; certificate chains are the released ones (COVER-003, COVER-004) regenerated from hash-pinned streams; not refereed; not re-run for this ledger
- Source verification: gh-api 2026-12-28
- Notes: The cited url is the released N_6 repository, whose results are inputs of the bridge; the bridge sources themselves are not yet public. About 90 job-hours of CI. AI-produced, not read by a human expert.

### WORST-004: Exact value of S_7 = 26433/17672: verified in Lean (CI replay), modulo the listed assumptions (public DOI record)

- Status: **FORMALISED-Lean** (source date 2026-12-28)
- Statement: Lean 4 theorem Delta5.WorstTime.S7R.dubatsS_seven_eq_X : Bridge.dubatsS 7 = 26433/17672, with no hypothesis left in the statement, where Bridge.dubatsS k is worstTime (k-1) (1/(k+1)). Under our reading (S_7 = the worst lonely time of seven runners at level 1/8, called worstTime 6 (1/8) in our notation, with Dubats' S_k equal to our T_(k-1)) this is the value 26433/17672 for S_7: the upper bound from 49 machine statements (16 unit statements HUnit, 33 slab statements HSlab; 20,114,769 leaves in 6,302 certificate parts) together with the cover table, the slab lemma and the tiles (Lemma U, W_3) of earlier Lean files, and the lower bound from an earlier Lean file (TLB, D6). The three list hypotheses of the intermediate theorem dubatsS_seven_eq_X_of_lists (the N_6 search lists and P1) are discharged from the finished N_6 = 2 replay (COVER-004); they were not recompiled in the S_7 replay (compiled oleans hash-pinned in the record). A value of S_7 is also stated in a manuscript of Dubats (repository of WORST-001); we did not re-read his statement for this row and make no comparison claim.
- Who: V. Bonfioli (ElVec1o)
- Source: doi:10.5281/zenodo.25724702; https://github.com/ElVec1o/lrc-s7-worst-time-lean
- Lean: repo ElVec1o/lrc-s7-worst-time-lean v1.0.0 (Zenodo record 2026-12-28, DOI 10.5281/zenodo.25724702, concept DOI 10.5281/zenodo.25724701); CI record (dated facts of the maintainer): GitHub Actions in the CI helper repository ElVec1o/lrc-s7-lean-replay (private since 2026-12-28, public from 2026-12-27T19:35Z to 2026-12-28): run 52160712006 (base and 29 of 30 chunks green; chunk 16 cancelled at the job time limit), run 52257337544 (rerun of chunk 16 as 16 single-lane jobs, green), final run 52293637132 (FINAL PASS, 2026-12-28: each of the 6,302 parts has exactly one ledger line, 12 negative controls rejected and 4 positive controls accepted, closure file check 0 mismatches). 6,302 parts, 20,114,769 leaves, about 137 job-hours of CI. The final-run log is included in the repository (data/ci_logs); the CI runs themselves are not openly checkable.
- Axioms: propext, Classical.choice, Quot.sound (#print axioms in the final run for S7R.Ck.hunit, S7R.Ck.hslab, S7R.dubatsS_seven_eq_X_of_lists and S7R.dubatsS_seven_eq_X; no sorry, no native_decide)
- What we checked: Final-run axiom output, the repository README and its technical note read on 2026-12-28 and 2026-12-29; the Lean sources were not re-read line by line for this row; not refereed; not peer reviewed. Assumptions and what is not covered: (1) the identification of Dubats' S_7 with worstTime 6 (1/8), and that worstTime, UnitWin and SlabStmt formalise the intended problem, is a reading of definitions, not a Lean theorem; (2) N_5 = 2 and N_6 = 2 are used from their own earlier replays (COVER-003, COVER-004), not recompiled here; (3) the cover table, the slab lemma, the tiles (Lemma U, W_3) and the lower bound are Lean theorems from earlier working sessions, carried over, not re-derived in this replay; (4) the Rust generators of the 49 statements and certificates were reviewed by working sessions (Claude models), not by Lean (every statement is re-checked by the Lean kernel, so the generator is outside the trust base for soundness, but whether the generated statements are the intended ones is a reading); (5) not refereed
- Source verification: zenodo-api 2026-12-29 (record 25724702, v1.0.0, concept 25724701); CI run reports and final-run axiom output read 2026-12-28; helper repository private, runs not openly checkable
- Notes: Label: verified in Lean (CI replay), modulo the assumptions listed in our_check (these match the Scope section of the repository README). Replaces the 0.1.4 label text, which said the Lean sources were not yet released as a DOI record: they are now released as the DOI record in this row. Earlier (0.1.3) label was proved modulo assumptions, computed, not Lean; that version used engine certificates and an independent Rust checker, which the Lean replay supersedes. Together with the S_6 record (WORST-002) this is one of the two replay records of the same method (kernel replay of machine statements on GitHub Actions). AI-produced, not read by a human expert. Credit: the sequence S_k is Dubats' (WORST-001); his S_k is our T_(k-1) (dated facts only).

## Structure of counterexamples

### OTHER-001: Relations among counterexample speeds

- Status: **PROVED-unrefereed** (source date 2026-09-05)
- Statement: Any counterexample or tight instance has a nonzero integer relation m with m.n = 0 and 0 < ||m||_1 <= min(2k+3, ((k+1)/(k-1)) flt(k)).
- Who: M. Beck, S. Everett
- Source: https://arxiv.org/abs/2609.06259
- What we checked: not re-derived by us
- Source verification: arxiv-abs 2026-12-26
- Notes: Journal status not checked (UNVERIFIED).

## Chains

### CHAIN-001: Linearly many doubling chains: at most floor(N/13) chains clear above 1/N (claimed, Lean)

- Status: **CLAIMED-unverified** (source date 2026-12-27)
- Statement: Paper of release v4.2.0 (dated 2026-12-27), Theorem 1.1: for N >= 1, k = N-1 distinct positive integer speeds partitioned into at most floor(N/13) doubling chains h, 2h, 4h, ... have clear-time measure U_N(V) > 1/625; for arbitrary positive real speeds partitioned into at most floor(N/13) doubling chains there is t with ||vt|| > 1/N for all v. Corollary 1.2 (not Lean, audited by the author): at most floor(N/100) chains with ratios in {3, 3/2}, U_N >= 7/10000. The author labels the theorem Lean 4 FULL (package DoublingChainsN13, theorems doubling_chains_int_measure and doubling_chains_real_exists).
- Who: D. H. Silver
- Source: doi:10.5281/zenodo.25305946; https://github.com/silverdavi/lonely-runner/releases/tag/v4.2.0
- What we checked: We have not checked this work and make no statement on its correctness. Lean sources were read as text only and not compiled by us; a text search found no sorry, admit, native_decide, axiom, unsafe or opaque token in the 7 modules (4,395 lines). Under our reading we re-computed instances, listed in CHAIN-002.
- Source verification: github-release-api re-read 2026-12-28 19:10 UTC; paper and Lean text read 2026-12-29; Zenodo API re-read 2026-12-28 19:10 UTC (machine clock): concept 25305946 lists no version record for v4.2.0 (nor v4.0.0, v4.1.0; latest is v3.0.0, record 25420817); cite the concept DOI plus the GitHub tag
- Notes: The paper states the previous bound as at most 9 chains for all k (at most 10 for k >= 79 or k in {19,20,21}) from his v3.0.0. The word doubling in this row is about chains of speeds h, 2h, 4h; it is not our doubling route for bad-set matchings. The paper does not cite our work.

### CHAIN-002: Silver doubling chains: instance values recomputed under our reading

- Status: **COMPUTED** (source date 2026-12-29)
- Statement: Exact clear measures U_N(V) for V a union of doubling chains with odd heads, with N = |V|+1 and at most floor(N/13) chains: one chain of length L = 12..21 (N = 13..22) with up to 14 odd heads each, fewer for large L (all values 0.2577 to 0.2898), and the minimum over odd heads up to 15 (up to 9 for three chains) for the cases N = 26 (12+13), N = 27 (13+13) and N = 39 (12+12+14 and 13+13+12): minima 0.2654, 0.2668, 0.2764, 0.2752.
- Who: V. Bonfioli (ElVec1o) (re-computation of statements of D. H. Silver)
- Source: doi:10.5281/zenodo.25305946; https://github.com/silverdavi/lonely-runner/releases/tag/v4.2.0
- What we checked: Own Rust programs, exact integer arithmetic on the grid of cell midpoints (all breakpoints of ||vt|| = 1/N are multiples of 1/(N lcm V)). All tested values are far above 1/625. These are instances in a small search range, not a test of the theorem, and no extremal configuration was searched.
- Source verification: own computation 2026-12-29 (SILVER_READ/code/chainU.rs and multichainU.rs, outputs in SILVER_READ/out)
- Notes: Remark 3.1 of the paper (999 speeds, N = 1000, 76 chains) was also checked by hand for its counts (975 + 24 speeds, 76 chains, 76*13 = 988 <= 999) and for the clearing time 1/157 + 1/(3H); not a program run.

### CHAIN-003: Doubling-chain conjecture B and B+: statement and computed support only (conjecture of the maintainer)

- Status: **COMPUTED** (source date 2026-12-29)
- Statement: Conjecture B (a conjecture, not a theorem): let V be a set of k >= 4 positive integers, let C(V) be the least number of doubling chains h, 2h, 4h, ... into which V can be partitioned (C(V) = |V| minus the number of v in V with v/2 in V), and let ML(V) = max over t of min over v in V of ||vt||. If C(V) <= ceil(k/2) and V is not a dilate of {1,...,k}, then ML(V) > 1/(k+1). Conjecture B+ (also a conjecture): for such V, (k+1) ML(V) >= (k+1)/k for k even and >= 2(k+1)/(2k+1) for k odd. Computed support (exact integer arithmetic, primitive sets V in [1,H], no counterexample found): (a) census for k = 4..8 and H = 64, 128, 256 (for k = 8 and H = 256: 329,059,942 sets examined) with 0 non-interval sets at or below 1/(k+1); the minimum of (k+1) ML over non-interval sets is 5/4, 12/11, 7/6, 16/15, 9/8 for k = 4..8, stable from H = 64 to 256; (b) k = 4, 5, 6 at H = 512 and k = 9, 10 at H = 64 and 128, same outcome, minima 5/4, 12/11, 7/6, 20/19, 11/10, equal to the B+ bound in every row examined (k = 7 and 8 at H = 512 were not completed); (c) tight sets inside the window [1,2k] for the 20 primes p = 2k+1 with k = 5, 6, 8, 9, 11, 14, 15, 18, 20, 21, 23, 26, 29, 30, 33, 35, 36, 39, 41, 44: only {1,...,k} and 2{1,...,k}, plus {1,3,4,5,9} at k = 5; (d) control: brute force over all 10,400,600 thirteen-subsets of [1,26] gives exactly 3 tight sets: {1,...,13}, {1,...,11,13,24} and 2{1,...,13}.
- Who: V. Bonfioli (ElVec1o), computed by the maintainer's seats; data not yet published
- Source: https://github.com/ElVec1o/lonely-runner-status-ledger
- What we checked: Own Rust programs, exact integer arithmetic (sets passing a filter are certified by an explicit rational time; exact ML by the algorithm of the spectrum catalogue, SPEC-001, and every tight set cross-checked by a second algorithm). The census is a finite range: k = 4..8 (and 9, 10 at H <= 128), heights <= 256 (512 for k = 4, 5, 6); nothing is said for larger k or heights. The program was checked against the known tight sets (all primitive 7-subsets of [1,63], 550,524,108 sets: exactly the three tight sets known for k = 7). The window search prunes only with explicit witnesses, kill-and-resume tested at k = 33 (byte-identical output). This is not a proof of B or B+ for any k. The data, programs and the Lean-free note on this conjecture are unreleased; the ledger records the statement as a dated claim of the maintainer, as support the reader cannot yet check.
- Source verification: own computation 2026-12-29; prior art read 2026-12-29 (sources named in the notes)
- Notes: Prior art, dated facts (state of our reading on 2026-12-29; no statement about anyone's proof): the sets with C(V) <= ceil(k/2) are not treated as a class in the sources we read. Zhang (arXiv 2608.13599v3, 18 Oct 2026) records that for at most five speeds the tight sets are known completely ({1,...,k} and the sporadic {1,3,4,7} and {1,3,4,5,9}); combined with a hand count of C(V) this gives B for k <= 5 under our reading. We did not find in Zhang or in Goddyn and Wong (Integers 6 (2006), A38) a complete classification of tight sets for six or seven speeds, so B for k = 6, 7 is not implied by what we read. Claims of tight classifications for larger k by 1337isnot1337 are unrefereed and not checked by us; under our reading they would give B for some k in 8..13. For general k we found no source stating B or B+ and regard it as open as far as we know (a statement about our search). Related claims of D. H. Silver (CHAIN-001, release v4.2.0, concept DOI 10.5281/zenodo.25305946): Theorem 1.1, claimed, at most floor(N/13) doubling chains give clear measure > 1/625 (labelled Lean 4 FULL by the author); and Theorem E(1) of his proofs/THEOREMS.md (claimed, non-strict ML >= 1/(k+1) up to three chains). These are claims, not checked by us, and are about a different range of chain counts; they do not state B. See also CHAIN-004. Our own two-chain theorem is CHAIN-004. The notion of doubling chain is Silver's; no priority statement is made.

### CHAIN-004: Two doubling chains: ML(V) > 1/(k+1) for 3 <= k <= 1000 in Lean (unreleased), conditional tail

- Status: **FORMALISED-Lean** (source date 2026-12-29)
- Statement: Theorem C2 of the maintainer: let V = g{a 2^i : 0 <= i < l_a} union g{b 2^j : 0 <= j < l_b} with g, a, b > 0, gcd(a,b) = 1 and k = l_a + l_b >= 3 (a union of two doubling chains). Then there is a real t with ||vt|| > 1/(k+1) for all v in V, hence ML(V) > 1/(k+1), unless V is g{1,2,3} or g{1,2,3,4} (the exceptional shapes, both with ML = 1/(k+1) computed). Lean 4 statements: Delta5.ChainsC2.two_chain_strict_le and two_chain_ML_le for 3 <= k <= 1000, unconditional; for k > 1000 the theorems two_chain_strict_tail and two_chain_ML_tail take the hypothesis TailHyp, the inequality (k+1)^2 2^k < 16 (k-2)^2 Lodd(k) for all k > 1000, computed true for 5 <= k <= 10^6 and not proved. Not formalised: TailHyp, the tightness of the exceptional shapes (computed only), the window lemmas. The Lean statement does not assume maximality of the chains.
- Who: V. Bonfioli (ElVec1o), Lean written and compiled by the maintainer's seats; unreleased
- Source: https://github.com/ElVec1o/lonely-runner-status-ledger
- Lean: development tree, project LRSpectrumFull (Lean 4.30, Mathlib), directory Delta5/ChainsC2, 8 modules, 882 lines; compiled 2026-12-29; unreleased, no public repository or DOI yet
- Axioms: standard axioms (propext, Classical.choice, Quot.sound) by #print axioms on the four main theorems as reported by the maintainer's compile of 2026-12-29; no sorry, no native_decide; not checkable by readers until released
- What we checked: Lean files compiled by us on 2026-12-29 (modules one at a time); the hand proof (residue filter, an explicit time on the 1/3-orbit, a product bound) was written by us; a 10^6-set random falsification run found 0 failures; not read by a human expert, not refereed. Ours is not a public formalisation yet: this row is a dated statement of the maintainer whose supporting material is not public, like WORST-003. Not claimed: the tail k > 1000 in Lean, tightness of the exceptions in Lean, B in general.
- Source verification: own compile 2026-12-29; prior art read 2026-12-29
- Notes: Prior art, dated facts (our reading; no statement about anyone's proof): (i) D. H. Silver, release v4.2.0 (2026-12-27T11:05Z), Theorem 1.1 (claimed, CHAIN-001): for N = k+1 >= 26 and at most floor(N/13) = 2 chains, the strict inequality; under our reading this implies the strict part of C2 for every k >= 25, with no exceptional sets. (ii) A. Dubickas, Glasnik Matematicki 46 (2011), no. 1, 25-30, doi:10.3336/gm.46.1.05, Theorem 1.1 (strict, for n >= 32 and speeds with v_{j+h} >= (n+1) v_j, h = floor((n+1)/(12e))): by a hand count of ours (not machine-checked) it applies to a union of two doubling chains for all n >= 685 and fails to apply at n = 684, so under our reading it implies the strict inequality of C2 for k >= 685. Hence under our reading the content of C2 that is not implied by these two statements is the range 3 <= k <= 24 and the exceptional list {1,2,3}, {1,2,3,4}; the Lean statement for 3 <= k <= 1000 and the explicit time are ours. (iii) Earlier non-strict statements of Silver for k below 25 (Theorem E(1) of his proofs/THEOREMS.md, claimed, up to three chains; v3.0.0, Theorem 7.1(2)) give only ML >= 1/(k+1). (iv) Ratio-2 statements of Pandey and of Barajas and Serra (as reported by Dubickas; the second not read by us) are non-strict and concern separated chains. (v) For small k the tight sets are classified in the sources named in CHAIN-003. No priority statement is made. AI-produced, not read by a human expert.

## Zonotopes

### ZONO-001: Dilation 4/3 for five-dimensional cosimple zonotopes (claimed, Lean spine plus computer base)

- Status: **CLAIMED-unverified** (source date 2026-12-27)
- Statement: Paper of release v4.2.0, Theorem 1.3, addressing Question 1.17 of Blanco, Criado and Santos (arXiv:2603.24784v4): for every spanning cosimple integral list U in Z^{5 x n}, n >= 6, a strong 6-column integral list W in the lattice of U has W[-1,1]^6 inside rho K with rho <= 1 for S <= 511, rho <= 4/3 for 512 <= S <= 7775 and rho <= 1 + 2 S^(-1/5) <= 4/3 for S >= 7776 (S the normalized minor sum). The author labels the structural spine Lean 4 and the finite base cases audited C++17 and Python searches (36,045 higher-rank profiles, 21,986 seven-column profiles, 0 survivors).
- Who: D. H. Silver
- Source: doi:10.5281/zenodo.25305946; https://github.com/silverdavi/lonely-runner/releases/tag/v4.2.0
- What we checked: We have not checked this work and make no statement on its correctness. Lean sources were read as text only and not compiled by us. Under our reading the Lean main theorems unit_containment_le_511 and four_thirds_dilation_all_n take the base predicates (SevenColUnitBase, SevenColFourThirdsBase, HigherRankSingletonBase, MinkowskiTwoSingletonLiftBase) as hypotheses; the paper says the same. The C++ and Python search sources named in the paper (rank.cpp, slopes.cpp, shadow.cpp, audit_rank.py) were not found in the cloned repository tree at tag v4.2.0.
- Source verification: github-release-api re-read 2026-12-28 19:10 UTC; paper and Lean text read 2026-12-29
- Notes: Related to his v4.0.0 12-dimensional counterexample to the same question. No overlap with our zonotope row CPLX-007 (covering radius of lonely-runner zonotopes) known to us; the word zonotope is shared, the statements differ.

## Time window

### TWIN-001: Time windows J(k,m): k added speeds, true for k <= 6, false for k >= 9 (ours)

- Status: **FORMALISED-Lean** (source date 2026-12-01)
- Statement: Write N = m+k+1 and I_k(m) = [1/N, (N-1)/(mN)]. At every time of the window each speed v <= m satisfies ||vt|| >= 1/N. J(k,m): for all positive integers w_1,...,w_k some t in I_k(m) makes all w_i have ||w_i t|| >= 1/N. J(k): J(k,m) for every m >= k. Main theorem as stated in the README: (a) J(k,m) holds for every m >= k when k <= 6; (b) J(7,m) holds for 8 <= m <= 40; (c) there is m_0, with no value given, such that J(7,m) and J(8,m) hold for every m >= m_0; (d) for every k >= 9, J(k,m) is false for infinitely many m (witnesses at N = 315l+64, nine explicit speeds for k = 9); (e) for k >= 35 and m >= max(k+1, 730-k), J(k,m) is false. Whether J(7,m) and J(8,m) hold for every m is open. A true J(k,m) gives ML([m] with k further speeds) >= 1/(m+k+1); a failure of J(k,m) is not a counterexample to the Lonely Runner Conjecture.
- Who: V. Bonfioli (ElVec1o)
- Source: doi:10.5281/zenodo.24721483; https://github.com/ElVec1o/lonely-runner-time-windows
- Lean: repo lonely-runner-time-windows v1.0.1 (lean/; statements J12.JStatement_one and JStatement_two, J3.J3, J45.J4, J56.J5, J6.J6, PX.two_thresholds_eight, as listed in the README table)
- Axioms: propext, Classical.choice, Quot.sound (acceptance audit as stated in the README; not re-run for this ledger)
- What we checked: README read on 2026-12-29 and compared with the dates and DOI of the Zenodo record; Lean files not rebuilt for this ledger. As stated in the README: all 6109 Lean modules were compiled from a fresh copy of the sources on the author's machine with prebuilt Mathlib, no other person or machine built the package, the kernel replay tool was run on 30 of the 6109 modules only, and all reviews were AI passes. That the Lean statements formalise the stated theorems is a reading of definitions.
- Source verification: github-api and zenodo-api 2026-12-29
- Notes: Version 1.0.1 dated 2026-12-01 (credit correction: the example 4, 6, 10 is due to the note of 1337isnot1337); version DOI 10.5281/zenodo.24721483; concept DOI 10.5281/zenodo.24721141; version 1.0.0 = 10.5281/zenodo.24721142. Prior statements for one and two added speeds, credited as in the README ('not new for k <= 2') and in the prior-work section of the paper: for one added speed the value of ML([m] with w) is attributed there to D. D.-F. Liu and X. Zhu (via Liu's survey, Taiwanese J. Math. 12 (2008), Theorem 7); for two added speeds a time in an interval contained in the window is stated in the note of 1337isnot1337 (repository solved-conjectures, folder lonely-runner-two-insertions; not checked by us). The same section lists, as claimed by others and not checked by us, consequences for ML for three, four and fixed k with large m (an unrefereed repository of Alswek123, commit b1b7374f, 2026-11-26) and for k <= 2 (D. H. Silver). The window form for k >= 3 and the failure for large k are stated in the README as put forward there. AI-produced, not read by a human expert. Related records of other authors on ML for sets of the form [m] with extra speeds: CASES-013, CASES-014.

## Universal clearance

### UNIV-001: Universal lower bound ML(V) > (1+c)/(2n) with an absolute constant c (Hu and Jing)

- Status: **PROVED-unrefereed** (source date 2026-10-16)
- Statement: As stated in Theorem 1.1 of arXiv:2610.23790v1 ("Near optimal gap in the Lonely Runner Conjecture", 25 pages, math.NT with math.CO): there is an absolute constant c > 0 such that ML(V) > (1+c)/(2n) for every set V of n >= 2 distinct positive integers. Here n = |V| counts the nonzero relative speeds (moving speeds), so the conjectured bound in the same notation is ML(V) >= 1/(n+1), the paper speaking of n+1 runners. Stated stronger form: the measure of {t : ||vt|| > 1/(2n) for all v in V} exceeds an absolute constant kappa_0, and one may take c = kappa_0/2. The paper says its constants are explicit and not optimised, and Section 8 gives kappa_0 = min{kappa(64, 1/64), 5/96} with kappa from its Theorem 7.2; under our reading no numerical value of c or kappa_0 is printed, and we did not evaluate it. The text draws one further consequence, a bound P(eps) >= (1+c)/(2 eps) for the pyjama problem; it states no other consequence for the conjecture itself.
- Who: X. Hu and Y. Jing (Xiyu Hu, Yifan Jing, as listed on arXiv)
- Source: https://arxiv.org/abs/2610.23790
- What we checked: Not checked by us as a proof. Under our reading, 2027-01-02: we read the arXiv API record, the abstract page, and in the PDF (v1) the Introduction, the AI statement and Section 8 (final assembly); the proofs of Sections 3 to 7 were not read and nothing was computed.
- Source verification: arXiv API (export.arxiv.org/api/query?id_list=2610.23790) and https://arxiv.org/abs/2610.23790, retrieved 2027-01-02 08:36 UTC: single version v1, submitted 2026-10-16 (API updated field 2026-10-16T17:19:46Z), authors Xiyu Hu and Yifan Jing; PDF https://arxiv.org/pdf/2610.23790 retrieved the same day
- Notes: AI statement of the paper (as stated): ChatGPT 6 Astra and ChatGPT 6 Pro were used for verifying arguments, turning informal proofs into rigorous ones, exploring refinements and (Astra) language polishing; the authors state the models could not improve the bound on their own. The paper cites Bedert (arXiv 2511.16636, as [Bed25]) and Tao (2018) as earlier improvements that are not of constant relative size. Chronology of explicit constants for the universal statement (dated facts only): Ren, 10.5281/zenodo.25183000 (2026-12-14), a proportion-of-times statement with 0.504/n (WINDOW-007, record page only); Dubats 0.5275/k, claim in the repository on 2026-12-16 and Lean claim 2026-12-17 (UNIV-002); Silver 0.505/k, public in silverdavi/lonely-runner v2.0.0 on 2026-12-16 (UNIV-003). These are constant-factor statements for large k and are of a different kind from the exact values of the classes in the other rows.

### UNIV-002: Universal clearance ML(V) > 211/(400k) = 0.5275/k with a Lean claim (Dubats)

- Status: **CLAIMED-unverified** (source date 2026-12-16)
- Statement: As stated in the repository manthedan/lonely-runner (gain55-preprint) and in the Lean statement LonelyRunner.gain55 (file gain55/Challenge.lean of manthedan/lonely-runner-formal, tag v1.0.0): for every finite set V of naturals with card V >= 2 and all elements positive, the Lebesgue measure of {t in [0,1] : 211/(400 card V) < distance from v t to the nearest integer for every v in V} exceeds 10^-14. Hence ML(V) > 0.5275/k, where k = card V counts the moving speeds (the stationary observer is not counted). The README describes it as a 5.5 percent gain over the union bound 1/(2k) and as following Hu and Jing.
- Who: D. Dubats (GitHub account manthedan; Zenodo author Dubats, Daniel)
- Source: doi:10.5281/zenodo.25406094; https://zenodo.org/records/25406094
- Lean: Statement theorem LonelyRunner.gain55 in gain55/Challenge.lean (proof file Solution.lean per the repository STATE.md); repository https://github.com/manthedan/lonely-runner-formal (tag v1.0.0, created 2026-12-17T17:40:35Z, MIT)
- Axioms: As stated, not checked by us: standard axioms propext, Classical.choice, Quot.sound (Zenodo description and STATE.md); STATE.md states no sorry, admit, axiom, native_decide or unsafe in the 174 Lean files of gain55 apart from the challenge placeholder
- What we checked: Not checked by us; no Lean was run and no proof was read. Under our reading, 2027-01-02: we read the Zenodo record metadata, the repository README, STATE.md, the gain55-preprint README and Lean README, the commit history of the directory, and the statement file Challenge.lean (whose body is the placeholder sorry, as the comparator format requires). No statement on correctness.
- Source verification: Zenodo API https://zenodo.org/api/records/25406094 retrieved 2027-01-02 (DOI 10.5281/zenodo.25406094, concept 25406093, created 2026-12-19T05:32:17Z, publication date 2026-12-19, version v1.0.0, license mit-license, title Lonely Runner & Additive Combinatorics - Lean 4 Formalizations v1.0.0); GitHub API (gh api) on manthedan/lonely-runner and manthedan/lonely-runner-formal, 2027-01-02
- Notes: Dated facts from the GitHub commit history of manthedan/lonely-runner (commit dates as recorded in git, set by the committer): 2026-12-16T12:49:37Z, commit 0660a279 adds the preprint "A 5.5 percent gain in the Lonely Runner problem" with a partial Lean supplement; the README of that commit says, as stated, that Lean verifies the claim through eight speeds and selected steps and that the full argument awaits independent review, and the abstract says "we propose". 2026-12-17T14:07:54Z, commit 6f981260, message "Prove inequality (34) and the unconditional 5.5% Lonely Runner bound in Lean". 2026-12-19: Zenodo record. The Zenodo description (as stated) covers seven Lake packages, Lean 4.37.0, 913 module files, about 120,400 lines, zero sorry; the gain55 README of the main repository speaks of Lean 4.34 and the lean-toolchain of the formal repository reads v4.37.0; we did not reconcile the two statements. Other claims in the same repository (0.53565/k for large k, coprime statements) are marked by the author as conditional or AI-audited and are not recorded here. License: the LICENSE files say they cover code only and exclude manuscripts, prose and parameter tables (GitHub reports NOASSERTION for the main repository; the formal repository is MIT; the Zenodo record says mit-license). Author states that AI systems generated the arguments, formalizations and exposition under his direction, that no human mathematician has reviewed the results, and that the claim is registered at Palomar (PALOMAR-2026-12-21-000093, as stated there; not opened by us). This DOI is the record of Dubats; it was attributed to Silver in an earlier unchecked note, which is corrected. See UNIV-001 for the chronology, WORST-001 and COVER-007 for other statements of the same author.

### UNIV-003: Universal clearance ML(V) > 101/(200k) = 0.505/k (Silver, claimed, Lean core)

- Status: **CLAIMED-unverified** (source date 2026-12-16)
- Statement: As stated in the repository (Challenge.lean and README): for every finite set V of k >= 2 positive integers and 0 <= delta <= 1/100, delta + (12/5) vac(V,(1+delta)/(2k)) > 1/100; consequences ML(V) > 101/(200k) and half-radius vacancy above 1/240. Further conditional statements in the same repository: 0.60035/k (sparse case) and 0.6017/k (prime profile) under structural hypotheses. Stated: Lean 4.36, 130 modules, no sorry or native_decide, standard axioms.
- Who: D. H. Silver
- Source: doi:10.5281/zenodo.25305947; https://github.com/silverdavi/lonely-runner
- What we checked: Not checked by us. Under our reading, 2027-01-02, we read the README, the statements in Challenge.lean (stated with sorry in the comparator format) and the yaml file; we did not compile anything and did not check any proof. No statement on correctness.
- Source verification: GitHub API (gh api) on silverdavi/lonely-runner, retrieved 2027-01-02 (release v2.0.0 published_at 2026-12-16T20:28:18Z, created_at 2026-12-16T20:28:11Z; tag v2.0.0 commit ce55b25d; README and file tree at ref v2.0.0 read); Zenodo API https://zenodo.org/api/records/25305947 retrieved 2027-01-02 (DOI 10.5281/zenodo.25305947, concept 25305946, created 2026-12-16T20:27:37Z, publication date 2026-12-16, license mit-license, author Silver, David H.); https://github.com/silverdavi/lonely-runner-clearance-palomar README retrieved 2027-01-02
- Notes: Dated facts: 0.505/k does not occur in the README at tags v1.0.0, v1.0.1 and k18-v1.0.0 (checked by text search, 2027-01-02). It is present in the README from commit a405661f of 2026-12-16T17:11:18Z (message "v2.0.0: Panoramic SOTA & barriers paper, 15 public Lean 4 packages ..."), with the tag v2.0.0 (release 2026-12-16T20:28:18Z) and the Zenodo record 10.5281/zenodo.25305947 (2026-12-16, described as the v2.0.0 archive and listing the 0.505/k Lean core); the v2.0.0 README points to lean_sota/AtlasPublic/UniformClearance/ as the deductive core for ML(V) > 0.505/k (table row of the README, line 91 at that tag). The version 5.0.0 record 10.5281/zenodo.25771794 (2026-12-29) of the same series is the DOI previously cited here; the separate repository silverdavi/lonely-runner-clearance-palomar was created on 2026-12-30 (MIT). Priority sentence, as stated in the README of that repository (file README.md, line 7, section Scope and Priority Attribution): "No priority over Dubats is claimed on the universal gap constant alone." The v2.0.0 README does not contain that sentence (no mention of Dubats at that tag). Dates relative to UNIV-002, as recorded by git and the archives: Dubats commit 2026-12-16T12:49:37Z (claim "proposed", Lean partial), Silver commit 2026-12-16T17:11:18Z, Silver archive 2026-12-16T20:27:37Z, Dubats Lean claim commit 2026-12-17T14:07:54Z. Git commit dates are set by the committer and were not independently confirmed. Arithmetic note: 1/(k+1) is at least 0.505/k for k >= 2, so where the conjecture itself is known the bound is implied; it is a statement for large k. See UNIV-001 for the chronology. Unrefereed; AI-assisted as stated by the author.
