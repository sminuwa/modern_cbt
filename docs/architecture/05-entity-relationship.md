# 5. Entity Relationship Diagrams

Logical ER (not every column). Physical migrations come in later phases.

## 5.1 Master – tenancy & identity

```text
COLLEGE 1──* USER_MEMBERSHIP *──1 USER
COLLEGE 1──* ROLE (scoped)
USER *──* PERMISSION (via roles)

COLLEGE 1──* FACULTY 1──* DEPARTMENT 1──* PROGRAMME
PROGRAMME 1──* COURSE
CANDIDATE *──* COURSE (enrollment)
CANDIDATE *──1 COLLEGE
```

## 5.2 Master – question bank & examinations

```text
COLLEGE 1──* QUESTION_BANK 1──* QUESTION 1──* QUESTION_OPTION
QUESTION *──* MEDIA_ASSET

COLLEGE 1──* EXAMINATION
EXAMINATION 1──* EXAM_SECTION 1──* EXAM_QUESTION ──> QUESTION
EXAMINATION 1──* EXAM_APPROVAL
EXAMINATION 1──* EXAM_PUBLICATION 1──* EXAMINATION_PACKAGE
EXAMINATION_PACKAGE 1──* PACKAGE_SIGNATURE
EXAM_PUBLICATION 1──* EXAM_CENTRE_ASSIGNMENT ──> CENTRE
```

## 5.3 Master – centres

```text
CENTRE
  ├── centre_type: college_owned | commercial
  ├── 0..1 owning_college_id (college_owned)
  └── * CENTRE_COLLEGE_LINK (commercial multi-college)

CENTRE 1──* CENTRE_CREDENTIAL (scoped, revocable)
CENTRE 1──* DISTRIBUTION_JOB
```

## 5.4 Centre Runtime – operations

```text
CENTRE_PROFILE (singleton locally)
NETWORK_SETTINGS
RUNTIME_SETTINGS

WORKSTATION 1──* HARDWARE_DEVICE
WORKSTATION 1──* CANDIDATE_SESSION

IMPORTED_EXAM 1──* IMPORTED_SECTION 1──* IMPORTED_ITEM
IMPORTED_CANDIDATE

EXAM_SITTING 1──* CANDIDATE_SESSION
CANDIDATE_SESSION 1──* ATTENDANCE_RECORD
CANDIDATE_SESSION 1──1 ANSWER_SHEET 1──* ANSWER_EVENT
CANDIDATE_SESSION 1──0..1 LOCAL_SCORE

OUTBOX_EVENT (sync)
SYNC_CHECKPOINT
INBOUND_RECEIPT
```

## 5.5 Results flow entities

```text
Runtime LOCAL_SCORE / ANSWER_SHEET
        │ sync
        ▼
Master RESULT_IMPORT 1──* SCORE_ROW
SCORE_ROW 1──* MODERATION_RECORD
EXAMINATION 1──* RESULT_RELEASE
```

## 5.6 Cardinality notes

- One publication may assign many centres.
- One commercial centre may receive many colleges’ sittings over time, but each sitting is college-scoped.
- A candidate session is bound to exactly one workstation at a time; transfers require explicit incident workflow.
- Answer events are append-only; sheet state is a projection.
