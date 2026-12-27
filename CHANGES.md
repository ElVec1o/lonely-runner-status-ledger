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
