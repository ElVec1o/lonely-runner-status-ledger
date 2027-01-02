# Changes

## 0.1.0 (2026-12-26)

Initial ledger: 46 rows. Every DOI in the ledger was looked up in the Zenodo API on 2026-12-26 (record existence, title, date, concept record); arXiv identifiers were checked on the arXiv abstract pages (title, authors, submission date); the two journal papers were checked in Crossref; GitHub URLs returned HTTP 200. Items that could not be verified are marked UNVERIFIED in the `verification` or `notes` column.

Pre-release audit on 2026-12-26: wording audit of every row; rows CASES-008 to CASES-012, SHIFT-004, CPLX-004 and WORST-001 rewritten (CASES-012 now lists open items explicitly; CPLX-004 and SHIFT-004 statements re-read in the author's monograph text); one remark about a third party's provenance removed (SPEED-005); one sentence about unreleased material removed (COVER-005); `reports/VERIFICATION_REPORT.md` added; the checker's forbidden-wording list extended.

## 0.1.1 (2026-12-26)
No content change. Release cut after enabling the archive integration, so that this version receives a DOI. v0.1.0 has none.

## 0.1.2 (2026-12-28)

DOIs: version 0.1.1 is 10.5281/zenodo.25659949 and the concept DOI (all versions) is 10.5281/zenodo.25659948; both were read from the Zenodo API on 2026-12-28 (query by concept record 25659948) and added to `README.md` and `CITATION.cff`.

Content, 49 rows (3 added, 2 changed):

* CASES-012 (changed): the Bound1536 profiles [4,1] and [4,1,1] at at most 17 assigned positions and the profile [6] at at most 19 assigned positions are now searched; under our reading no counterexample exists in the searched region (CI runs 51935624696, 51935637373, 51935649661 and leaf dump run 52000783222). Older local node counts for profile [6], gap cases 8 to 11, differ slightly from the CI counts (both give 0 covers); the cause was not identified. Open items listed in the row. `reports/VERIFICATION_REPORT.md` has a new Section 7.
* WORST-002 (new): S_6 <= 55/42 in Lean, full replay passed on GitHub Actions (run 52133330508, final job green, standard axioms).
* WORST-003 (new): S_6 <= 13/7 and S_7 <= 15/8 in Lean, composed on CI from the released N_5 = 2 and N_6 = 2 (runs 52002935388 and 52076445449).
* WORST-004 (new): S_7 = 26433/17672 proved modulo assumptions by machine certificates and an independent checker, NOT in Lean, not refereed; a Lean replay is in progress and no claim is made about it.
* WORST-001 (note only): cross-reference to the rows above.
* README: counts, scope note for WORST-002 to WORST-004 (supporting repositories are CI helpers without release or DOI), citation text.
* Shifted-threshold material: checked against the README of the repository lonely-runner-shifted-threshold on 2026-12-28 (latest release v1.2.0, 2026-12-26). Rows CPLX-005 and CPLX-006 already match it. The multiplicative-gap statement (S1) and the related G1 material are not in that README, not released, and therefore not in the ledger.
* Checks: `ledger-check` run on the final files; `SHA256SUMS` regenerated after the last edit.

DOI of version 0.1.2: 10.5281/zenodo.25694084 (read from the Zenodo API after the release; the archive record is dated 2026-12-27 in UTC). Recorded in a commit after the tag; the tag v0.1.2 is unchanged.

## 0.1.3 (2026-12-28)

Content, 51 rows (2 added, 5 changed):

* CPLX-008 (new): shifted-threshold repository v1.3.0 (DOI 10.5281/zenodo.25694142, concept 10.5281/zenodo.25613689): S1 multiplicative-gap hardness for the shifted problem (NP-hard, not NP-complete; thresholds 1/32 and 43 ln n / n; weak hardness) and G1 constant-gap hardness for the unshifted problem; Rossner-Seifert 1996 and Eisenbrand-Rothvoss 2009 as related work only; relation to Silver Theorem 8.1 stated as dated facts.
* CPLX-009 (new): Lean status of S1 and G1 as stated in the repository: the semantic S1 and G1 theorems have no hardness content; the content is in G1_PT, gap_np_hard, gap_np_hard_tm, gap_np_hard_pos (a >= 53); no polynomial-time map for the shifted gap in Lean; CI run 51992010976 recorded as a dated fact (helper repository private).
* WORST-002 (changed): source replaced by the public record ElVec1o/lrc-s6-worst-time-lean v1.0.0, DOI 10.5281/zenodo.25698706 (concept 10.5281/zenodo.25698705); upper bound only; the list of what is not covered (N_5 layer not recompiled, definition-level reading of Dubats' S_6, generators reviewed by sessions and not by Lean, lower bound not included) is in the row; dated CI facts kept.
* WORST-004 (note added): one-line status note on unreleased development-tree conditional Lean work; the label is unchanged; a replay in progress is not claimed.
* CPLX-004, SHIFT-004, CPLX-005 (notes only): the concept DOI of the Silver archive (10.5281/zenodo.25305946) is added next to the cited version DOI 25420817 (v3.0.0); CPLX-005 points to CPLX-008 and CPLX-009. No other change to old rows.
* README: scope note now says that CI helper repositories are private after use and that the public sources are the released DOI repositories; counts and citation updated.
* Checks: DOIs 10.5281/zenodo.25694142 and 10.5281/zenodo.25698706 read from the Zenodo API on 2026-12-28; `ledger-check` run on the final files; `SHA256SUMS` regenerated after the last edit.

DOI of version 0.1.3: 10.5281/zenodo.25700009 (read from the Zenodo API after the release). Recorded in a commit after the tag; the tag v0.1.3 is unchanged.

## Unreleased corrections since v0.1.6 (on main, 2026-12-29)

These changes are on the main branch only. They are not in the v0.1.6 tag or its Zenodo archive (DOI 10.5281/zenodo.25727333); the next tagged version will carry them. 56 rows (2 changed). A correction and a sharpening of dated facts:

* SHIFT-003 (corrected): versions 0.1.0 to 0.1.6 (including the v0.1.6 archive) gave v1.2.0 (DOI 10.5281/zenodo.25643511, 2026-12-26) as the source of the densities 1/191 and 9/1271. Both densities are already in v1.1.0 of the shifted-threshold repository (GitHub release 2026-12-25T22:26:50Z, Zenodo record 10.5281/zenodo.25642359 created 2026-12-25T22:26:55Z; both records read from the Zenodo API on 2026-12-29). The doi and date fields now point to v1.1.0; v1.2.0 is named in the notes as a later version. The note also lists the earlier public densities of D. H. Silver (v3.0.0 and v2.0.0) as dated facts.
* SHIFT-005 (changed, notes only): dated relations made exact. His repository commit a405661 of 2026-12-16 17:11 UTC (contained in the tag and GitHub release v2.0.0, 2026-12-16 20:28 UTC) already contains the phased-window rules of Poliakova as files, the scale lattices 81^i 25^j b and 243^i 25^j b and the densities 1/141.41 and 1/141.06; our v1.0.0 is 2026-12-24 20:23, our v1.1.0 2026-12-25 22:26, his v4.1.0 2026-12-27 03:34.
* Counts unchanged: 56 rows. No statement of priority is made for either side.
* Checks: `ledger-check` run on the final files; `SHA256SUMS` regenerated after the last edit.

## 0.1.9 (2026-12-31)

Content, 74 rows (1 added, 2 changed). Dated facts only; records of other authors are recorded as claims and were not verified by the maintainer except where a row lists exact computations.

* CASES-015 (new): the shipped arithmetic of the k=10..19 route of the archive of CASES-008 (D. H. Silver, v3.0.0, 2026-12-19), recomputed by us in exact Rust integer and rational arithmetic on the shipped data only; label CLAIMED-unverified. Under our reading 925 of 925 floor inequalities at k=19, ten of ten comparisons C_k <= L_k for k=10..19, and 27 of 27 cells (351 prefix inequalities) reproduce. The k=19 comparison depends on which prime list is meant (92 primes in one file, 94 in another); we did not resolve which is intended. The prime gates (C++ searches) and the geometry lemmas were not examined by us. No statement is made on the correctness of the claim.
* COVER-002, COVER-006 (changed, notes and Lean field only): version 1.0.3 of the covering-at-infinity record (2026-12-29, DOI 10.5281/zenodo.25740439) cites the record of COVER-006; the notes of both rows now say so, and say that versions 1.0.0 to 1.0.2 did not. Version 0.1.8 stated that the two records do not cite each other; that holds for versions 1.0.0 to 1.0.2 only.
* README: counts and version line. Checks: `scripts/build_views.py` and `ledger-check` run on the final files; `SHA256SUMS` regenerated.
* DOI of this version: 10.5281/zenodo.25817568 (read from the Zenodo API on 2026-12-31, query by concept record 25659948; added in a commit after the tag).

## 0.1.8 (2026-12-29)

Content, 73 rows (14 added, 3 changed). Dated facts only; records of other authors are recorded as claims and were not verified by the maintainer except where a row lists exact computations.

* Dense window: WINDOW-003 to WINDOW-006 (Bettner and Rizzo, records 25582774, 25588808, 25588888, 25588819; version 1.0 of record 25582774 is 25545875), WINDOW-007 (Ren, record 25183000, record-page reading), WINDOW-008 (Hovden, record 25676425, statements only). The exact enumeration of the maintainer for N = 2,...,15 is stated in WINDOW-003 and WINDOW-008. WINDOW-002 (changed, notes only): the sentence on a range N <= 12,735 attributed to CASES-008 is replaced by dated references to these rows.
* Time windows: TWIN-001 (ours, J(k,m), version 1.0.1 of lonely-runner-time-windows, 2026-12-01).
* One-speed replacements and further records: SPEED-012 (H. Zhang, 25458894), SPEED-013 (Drillable, 25701835), SPEED-014 (Ogris repository and issue), CASES-013 (Olev, 25719776), CASES-014 (fireicecup repository). SPEED-010 (changed, notes only): dated references to SPEED-012 and SPEED-013.
* Finiteness of the least lonely time: COVER-006 (Henriksson, 24752118), COVER-007 (Dubats, claim W50A). COVER-002 (changed, notes only): the finiteness criterion of that record is stated and the two rows are cross-referenced.
* README: counts. Checks: `ledger-check` run on the final files; `ledger.json` and `LEDGER.md` regenerated; `SHA256SUMS` regenerated.
* DOI of this version: 10.5281/zenodo.25736282 (read from the Zenodo API on 2026-12-29, query by concept record 25659948; added in a commit after the tag).

## 0.1.7 (2026-12-29)

Content, 59 rows (3 added, 3 changed). Corrections since v0.1.6 now in the tagged version: SHIFT-003 (source and date corrected to v1.1.0 of the shifted-threshold repository, GitHub release 2026-12-25T22:26:50Z, Zenodo record 10.5281/zenodo.25642359; v1.2.0 named as a later version) and SHIFT-005 (notes: dated relations made exact, including the repository commit of 2026-12-16 of D. H. Silver; no statement of priority is made for either side). These two corrections were on main after the v0.1.6 archive and were not in it.

* CHAIN-003 (added, COMPUTED): the doubling-chain conjecture B (at most ceil(k/2) doubling chains and not a dilate of {1,...,k} imply ML(V) > 1/(k+1)) and its sharpening B+, stated as conjectures of the maintainer with their computed support only: census for k = 4..8 at heights up to 256 (k = 4, 5, 6 at 512; k = 9, 10 at 128), tight sets in the window [1,2k] for the 20 primes 2k+1 up to 89, and a brute-force control for k = 13. The row records prior art as dated facts (Zhang, Goddyn and Wong; classifications for at most five speeds; claims of Silver, CHAIN-001; unrefereed claims of 1337isnot1337). No counterexample found in the ranges; no proof of any case beyond the literature; the data are unreleased.
* CHAIN-004 (added, FORMALISED-Lean): the two-chain theorem for 3 <= k <= 1000 in Lean (standard axioms, compiled 2026-12-29), conditional tail hypothesis for k > 1000. The development files are unreleased, so the row is a dated statement of the maintainer, labelled as not yet checkable by readers (as WORST-003). Prior art: a claim of Silver (v4.2.0, Theorem 1.1) implies the strict part for k >= 25 and Dubickas (Glasnik Mat. 46 (2011), Theorem 1.1) for k >= 685, under our reading; the range not implied by these two is 3 <= k <= 24 plus the exceptional list {1,2,3} and {1,2,3,4}. No priority statement.
* CPLX-010 (added, COMPUTED): decoder size experiment tied to CPLX-008: greedy needle sizes fit 42.7 + 21.5 ln C per C, exact dual lower bound about 15.5 C; inconclusive on removing the logarithm.
* SHIFT-006 (changed): the row now records the full re-computation of computational sub-claims of the bundle of release v4.1.0 under our reading (Lemma 2.1 for all 68 rules, Table 2, density at three cutoffs, cutoff numbers, Table 3, samples of E(n) >= floor(n/88), explicit covers up to n = 100,000) and lists what was not recomputed (the proof of the asymptotic step, the union bound and jump-ahead lemma as proofs; the bundle scripts were not run). SHIFT-005 (changed): our_check now points to this list. No statement is made about the correctness of the proofs of the paper.
* Not added: no new row for the status of N_7 (no natural row exists; a dated re-planning experiment on merged boxes found no saving and stays out of the ledger).
* Counts: 59 rows, CLAIMED-unverified 8, COMPUTED 9, FORMALISED-Lean 20.
* Checks: `ledger-check` run on the final files; `SHA256SUMS` regenerated after the last edit.
* DOI of this version: 10.5281/zenodo.25734974 (read from the Zenodo API on 2026-12-29, query by concept record 25659948; added in a commit after the tag).

## 0.1.6 (2026-12-29)

Content, 56 rows (5 added). Rows for the releases v4.1.0 and v4.2.0 of D. H. Silver (repository silverdavi/lonely-runner, concept DOI 10.5281/zenodo.25305946):

* SHIFT-005 (added, CLAIMED-unverified): shifted excess density beyond 1/88 and E(n) >= floor(n/88) for n >= 1,787,820, as stated in the short paper of release v4.1.0 (paper dated 2026-12-26; GitHub release 2026-12-27T03:34Z). The paper labels it as exact rational and integer arithmetic in a Python bundle, with no proof assistant. Dated facts only: our shifted-threshold repository v1.2.0 (SHIFT-003) was released 2026-12-26T00:12Z; the paper cites Bonfioli's lonely-runner-covering v1.6.0 (as a separate benchmark) and does not cite the shifted-threshold repository.
* SHIFT-006 (added, COMPUTED): our recomputation of one named sub-claim: the principal-label coverage condition of Lemma 2.1 for the 24 listed rules, and their (T, g) pairs against Table 2; all 24 pass. Per-label savings, joint packing, the density and the finite cutoff were not recomputed; the bundle scripts were not run by us.
* CHAIN-001 (added, CLAIMED-unverified): at most floor(N/13) doubling chains give clear measure > 1/625, labelled Lean 4 FULL by the author (release v4.2.0, 2026-12-27T11:05Z). Lean sources were read as text only, not compiled; a text search found none of sorry, admit, native_decide, axiom, unsafe, opaque in the 7 modules.
* CHAIN-002 (added, COMPUTED): exact clear measures for instances (chain lengths 12 to 21; N = 26, 27, 39 minima over odd heads); all far above 1/625; instances in a small range, not a test of the theorem.
* ZONO-001 (added, CLAIMED-unverified): dilation 4/3 for five-dimensional cosimple zonotopes (Question 1.17 of Blanco, Criado and Santos), release v4.2.0. The author labels the Lean spine as Lean 4 and the finite base cases as audited C++17 and Python searches; the Lean main theorems take the four base predicates as hypotheses, as the paper states. The search sources named in the paper were not found in the repository tree at the tag.
* Dated fact, Zenodo: re-read 2026-12-28 19:10 UTC (machine clock), concept 10.5281/zenodo.25305946 lists records 25305947 and 25420817 (v3.0.0, 2026-12-19) only; there is no version record for v4.0.0, v4.1.0 or v4.2.0, so the rows cite the concept DOI and the GitHub release tags. GitHub release dates re-read from the releases API the same day: v4.1.0 2026-12-27T03:34:40Z, v4.2.0 2026-12-27T11:05:59Z.
* Counts: 56 rows, CLAIMED-unverified 8, COMPUTED 7, FORMALISED-Lean 19. No existing row changed. The ledger makes no statement on the correctness of these works; the rows record what the author states, dated, and what we recomputed.
* Checks: `ledger-check` run on the final files; `SHA256SUMS` regenerated after the last edit.
* DOI of this version: 10.5281/zenodo.25727333 (read from the Zenodo API on 2026-12-28, query by concept record 25659948; added in a commit after the tag).

## 0.1.5 (2026-12-29)

Content, 51 rows (2 changed):

* WORST-004 (changed): the Lean sources and the final CI log of the S_7 replay are now a public DOI record, ElVec1o/lrc-s7-worst-time-lean v1.0.0, DOI 10.5281/zenodo.25724702 (concept DOI 10.5281/zenodo.25724701; record read from the Zenodo API on 2026-12-29, published 2026-12-28). The label stays "verified in Lean (CI replay), modulo the listed assumptions"; the sentence "Lean sources not yet released as a DOI record" is replaced by the DOI. Dated facts unchanged: final run 52293637132 (2026-12-28), 6,302 parts, 20,114,769 leaves, about 137 job-hours, helper repository private. Assumptions unchanged and as in the Scope section of the repository README: reading of worstTime 6 (1/8) as Dubats' S_7; N_5 = 2 and N_6 = 2 inputs taken from earlier replays as hash-pinned artifacts, not recompiled; carried-over Lean pieces of earlier working sessions; Rust-generated statements reviewed by working sessions, not by Lean; not refereed. The url field now points to our record (it previously pointed to the repository of Dubats by mistake).
* WORST-002 (changed, note only): cites the S_6 record DOI 10.5281/zenodo.25698706 as before; a note says that the S_6 and S_7 records are the two replay records of the same method.
* Counts unchanged: 51 rows, FORMALISED-Lean 19, COMPUTED 5. README scope notes updated for WORST-004.
* Dated fact, no row change: the tight-sets note (Tight sets and one added speed in the lonely runner problem, version 1.0.2, DOI 10.5281/zenodo.25723084, 2026-12-28) corrected its n = 8 row: the census to height 256 is in the paper of Yi, Gill, Kim and Bu (Prop 20.2, Table 4), and to height 40 in Section 6.3 of Cordella. No ledger row states an n = 8 census, so no row was changed.
* Checks: `ledger-check` run on the final files; `SHA256SUMS` regenerated after the last edit.

DOI of version 0.1.5: 10.5281/zenodo.25725989 (read from the Zenodo API after the release; the archive record is dated 2026-12-28 in UTC). Recorded in a commit after the tag; the tag v0.1.5 is unchanged.

## 0.1.4 (2026-12-28)

Content, 51 rows (1 changed):

* WORST-004 (changed): the label moves from "proved modulo assumptions, computed, not Lean" to "verified in Lean (CI replay), conditional on the assumptions listed in the row" (status FORMALISED-Lean). Dated facts: Lean theorem `Delta5.WorstTime.S7R.dubatsS_seven_eq_X : Bridge.dubatsS 7 = 26433/17672` without hypothesis in the statement; 49 machine statements (16 unit, 33 slab; 20,114,769 leaves in 6,302 parts) checked by the Lean kernel on GitHub Actions in a private helper repository (runs 52160712006, 52257337544, final run 52293637132 of 2026-12-28; about 137 job-hours); axioms propext, Classical.choice, Quot.sound. Not covered, as listed in the row: the reading of worstTime 6 (1/8) as Dubats' S_7, the use of N_5 = 2 and N_6 = 2 from their earlier replays, carried-over Lean pieces of earlier working sessions (cover table, slab lemma, tiles, lower bound), generators reviewed by working sessions and not by Lean, not refereed. The Lean sources are not yet released as a DOI record and no DOI is claimed.
* README: counts (FORMALISED-Lean 19, COMPUTED 5), scope note for WORST-004, citation text, version.
* Wording: Dubats' S_k is our T_(k-1); his sequence is credited in WORST-001; no comparison with his S_7 statement is made.
* Checks: `ledger-check` run on the final files; `SHA256SUMS` regenerated after the last edit.

DOI of version 0.1.4: 10.5281/zenodo.25722705 (read from the Zenodo API after the release). Recorded in a commit after the tag; the tag v0.1.4 is unchanged.

## Unreleased additions since v0.1.9 (on main, 2027-01-02)

No version number, tag or DOI; the counts in `README.md` still describe version 0.1.9. The file `ledger.tsv` on main has 81 rows (7 added, 3 changed).

* WINDOW-009 (new): full edition of Lonely Runner VIII (Hovden, Zenodo 25844959, record created 2027-01-01, manuscript dated 2026-12-26), as stated; the Lean archive was read for statements only (nothing built or run); author-stated human review is cursory; CLAIMED-unverified.
* WINDOW-010 (new, COMPUTED): our exact enumeration for N = 2..40 (two implementations to N = 37, one for N = 38..40) reproduces the printed equality list, 0 mismatches.
* WINDOW-008 (changed): our_check and notes updated with the extended enumeration and a pointer to WINDOW-009.
* CASES-016 (new): Demin, Zenodo 25885723 (2027-01-02), as stated; not checked by us.
* SPEC-002 (new): Silver, fixed-core spectra and cutoffs 1/4 and 1/8 (DOI 10.5281/zenodo.25771794), as stated; not checked by us.
* UNIV-001, UNIV-002, UNIV-003 (new): dated chronology of universal clearance statements (Hu and Jing, Dubats 10.5281/zenodo.25406094, Silver clearance-palomar); dated facts only. The DOI 25406094 is the record of Dubats.
* SPEED-010, SPEED-011 (changed, notes only): a clarification that the recorded statement is Kravitz's original spectrum statement, distinct from the Giri-Kravitz Conjecture 1.5 of formal-conjectures issue 13235 and pull request 13236.
* Checks: `build_views.py` and `check.sh` run; `SHA256SUMS` regenerated.

## Unreleased, second additions (on main, 2027-01-02)

No version number, tag or DOI. Sourcing limits of the previous additions fixed:

* UNIV-001: arXiv record and PDF read (title, authors as listed, submission 2026-10-16, v1 only, Theorem 1.1, meaning of n, no numerical c printed); caveat "not re-read" removed for those items only.
* UNIV-002: Dubats' Zenodo record 25406094, repository and statement file read; dates of the repository claim (2026-12-16) and of the Lean claim (2026-12-17) recorded; licence facts; Lean not run.
* UNIV-003: now cites the v2.0.0 archive 10.5281/zenodo.25305947 (2026-12-16); release and commit times of v2.0.0 recorded; location of the priority sentence given.
* WINDOW-010: table published as reports/window_N2_40_table.tsv with reports/window_N2_40_README.md (39 rows, about 2 KB, no certificates); program source not yet published.
* Checks: `build_views.py` and `check.sh` run; `SHA256SUMS` regenerated.
