# Changes

## 0.1.0 (2026-12-26)

Initial ledger: 46 rows. Every DOI in the ledger was looked up in the Zenodo API on 2026-12-26 (record existence, title, date, concept record); arXiv identifiers were checked on the arXiv abstract pages (title, authors, submission date); the two journal papers were checked in Crossref; GitHub URLs returned HTTP 200. Items that could not be verified are marked UNVERIFIED in the `verification` or `notes` column.

Pre-release audit on 2026-12-26: wording audit of every row; rows CASES-008 to CASES-012, SHIFT-004, CPLX-004 and WORST-001 rewritten (CASES-012 now lists open items explicitly; CPLX-004 and SHIFT-004 statements re-read in the author's monograph text); one remark about a third party's provenance removed (SPEED-005); one sentence about unreleased material removed (COVER-005); `reports/VERIFICATION_REPORT.md` added; the checker's forbidden-wording list extended.

## 0.1.1 (2026-12-26)
No content change. Release cut after enabling the archive integration, so that this version receives a DOI. v0.1.0 has none.
