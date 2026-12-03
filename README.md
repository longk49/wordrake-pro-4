<h1 align="center">Wordrake Pro 4 - Prose Editing and Revision Software for Windows 10/11</h1>

<p align="center"><i>Wordrake Pro 4 is a prose editing and revision tool that flags clarity problems, redundant phrasing, and tone issues at the sentence level. It is built for professional writers, copyeditors, and anyone whose work depends on clean, consistent text.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-2b8a3e?style=flat&labelColor=24292e" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-166534?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-1f6feb?style=flat&labelColor=24292e" alt="Version 2026.1"></p>

<p align="center"><img src="./assets/cover.png" alt="Wordrake Pro 4 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://longk49.github.io/wordrake-pro-4/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Wordrake Pro 4

Wordrake Pro 4 is a desktop prose editing and revision application from Wordrake, a vendor that has focused on sentence-level writing analysis rather than document production. Unlike word processors that treat editing as an afterthought or grammar checkers that stop at spelling and punctuation, Wordrake Pro 4 works on the substance of a sentence: whether it is clear, whether it repeats itself, and whether its tone fits the context. It runs as a native Windows application and sits beside your existing writing tools rather than replacing them, so you can keep drafting in Word, Google Docs, or a plain text editor and bring finished copy into Wordrake Pro 4 for a revision pass.

The program was built for people who edit for a living or edit constantly as part of a larger job: copyeditors, technical writers, marketing teams, legal reviewers, and communications staff. It handles the file types those workflows produce, including Word documents, plain text, Markdown, and rich text, and it keeps a tracked rewrite history so a revision can be reviewed, compared, or rolled back. On a typical Windows machine it complements your word processor and reference tools: you write where you are comfortable, then use Wordrake Pro 4 as the last checkpoint before a draft goes out.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 version 1809 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 1.8 GHz | Quad-core 2.5 GHz or faster |
| RAM | 4 GB | 8 GB or more |
| GPU or network | No GPU required; internet for license activation | Internet for updates and cloud dictionary sync |
| Storage | 400 MB free space | 1 GB free on an SSD |
| Product-specific | Display at 1280x720 | Display at 1920x1080 for side-by-side revision view |

## What It Does

* Flags sentences whose structure makes them hard to parse, marking the specific clause that causes the problem.
* Detects redundant words and repeated phrasing within and across paragraphs, then suggests a trimmed version.
* Suggests tone adjustments, such as softening a demand or tightening a formal passage, based on the audience profile you select.
* Records every accepted and rejected rewrite in a tracked history that can be reviewed and rolled back at any point.
* Imports Word, Markdown, rich text, and plain text files and preserves headings and paragraph structure through the edit pass.
* Compares two drafts of the same document and lists the clarity, redundancy, and tone changes between them.
* Exports a clean revised document plus a separate change log describing what was altered and why.

## Why It's Useful

Most writing problems are not typos. They are sentences that are technically correct but tiring to read: clauses stacked in the wrong order, the same point made twice, or a formal tone applied to an audience that wanted something friendlier. These are exactly the problems a spell checker ignores and a busy editor skims past on a third read. Wordrake Pro 4 puts a marker on each one and explains the reasoning, which makes it useful both for fixing a draft and for learning what to stop doing in the next one.

The tracked rewrite history solves a quieter problem. When you revise a long document, it is easy to lose a sentence you liked or to forget why a change was made two days ago. Having every edit recorded means you can accept a suggestion, keep working, and still walk it back if the client or editor disagrees. For copyediting work in particular, that record is often the difference between a confident handoff and an argument about what changed.

It also fits team workflows without demanding that everyone switch tools. A writer can draft in Word as usual, run the file through Wordrake Pro 4, and return a revised version with a change log attached. Reviewers see exactly what was flagged and what was done about it, which shortens the back-and-forth that usually follows a heavy edit.

## Getting Started

1. Download the installer from the release page and run it, then launch Wordrake Pro 4 from the Start menu.
2. Sign in with your license key when prompted; the activation screen appears on first launch and can be reopened later from Help > Manage License.
3. Open Settings > Editing Profile and choose the audience profile that matches your work (Business, Technical, or General) so tone suggestions are calibrated correctly.
4. Open File > Open Document, pick a draft, and press Analyze to run the first clarity and redundancy pass.
5. Review the flagged sentences in the right-hand panel, accept or reject each suggestion, and confirm the results appear in the History tab before exporting.

## Common Tasks

**Run a clarity pass on a finished draft.** Open the document, press Analyze, and work through the Clarity tab from top to bottom. Each flagged sentence shows the problem clause highlighted, so you can accept the suggested rewrite or edit it in place.

**Check tone for a specific audience.** Choose an audience profile under Settings > Editing Profile, then press Analyze and open the Tone tab. Suggestions are ranked by how far the current sentence sits from the target register.

**Compare two versions of a document.** Open Tools > Compare Drafts, select the original and the revised file, and run the comparison. The report lists clarity, redundancy, and tone changes side by side, and can be exported as a change log.

**Roll back an edit you regret.** Open the History tab, find the sentence by its timestamp or search term, and press Revert. The document returns to the earlier wording while the rest of your edits stay in place.

## FAQ

### Does Wordrake Pro 4 change my document automatically?

No. Every suggestion must be accepted or rejected individually, and the original wording is preserved in the tracked history until you explicitly clear it. You can also run the tool in review-only mode, which produces a report without touching the file.

### Can I use my own style guide or house rules?

Yes. Under Settings > House Style you can add preferred terms, banned phrases, and capitalization rules, and Wordrake Pro 4 will flag violations alongside its standard clarity and redundancy checks.

### Does it work with documents written in Word or Google Docs?

It imports .docx, .rtf, .md, and .txt files, so you can draft wherever you like and bring the file in for a revision pass. Formatting such as headings and paragraph breaks is preserved through the edit.

### Where is my rewrite history stored?

History is kept in a local database in your user profile folder by default, and it can be pointed at a network location under Settings > Storage if your team wants a shared record. Clearing it requires an explicit confirmation step.

## Notes

Wordrake Pro 4 is a commercial product of Wordrake. Windows is a trademark of Microsoft Corporation. Other product names mentioned here are the property of their respective owners and are used for identification only.