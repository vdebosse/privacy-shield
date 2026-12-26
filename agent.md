# Taskaic Agent Guide

How any AI agent should work on this repository, whatever the model or harness (Claude Code, Codex, Gemini CLI, Cursor, Aider, a plain chat, or a person).

This is the canonical detailed guide. The root `AGENTS.md` provides project-wide
instructions for compatible harnesses; `.github/agents/taskaic.agent.md` defines
an optional selectable VS Code Copilot agent. Keep their entry-point instructions
consistent with this guide rather than copying the whole guide. Custom agents
must be selected; project instruction discovery depends on the active harness
and its settings, and neither mechanism guarantees compliance. If a harness does
not discover the project instructions, attach this file manually.

## 1. Read first, every session

1. This file.
2. `instructions.md`: what to build. It is the source of truth.
3. `instructions.md` section 12 (Progress) and section 11 (Decision log).
4. The last 20 commits (`git log --oneline -20`) and `git status`.

Do not start coding before you know the current milestone and what is in progress.

## 2. Project context

See `instructions.md` for the product summary, architecture, technology stack and scope.

## 3. Repository layout

See `instructions.md` for the project layout. Create folders as needed and record layout changes in the Decision log. Never commit `.env` files.

## 4. Working agreement

- **One small task at a time.** Finish it and run the tests before picking the next one. Commit only when permitted by the definition of done and the owner's instructions. No big-bang changes.
- **Plan briefly before editing.** State what you will change and which tests prove it.
- **Spec first.** If the work needs a change to `instructions.md`, change the spec and log the decision before changing code.

## Source Documents & Visual Preprocessing (`docling` + `workdir/doc-visuals.py`)

Treat `docs/src/` (or an appropriate non-committed path when a document is sensitive or restricted) as the working reference so source specifications, tickets, and diagrams are extracted once and reused without re-parsing originals:

1. **Extract once into `docs/src/<doc-slug>.md`:**
   - Before analysis or drafting from a specification, ticket, or reference document, convert text, headings, and tables using `docling convert --to md <source> --output /tmp/docling-out/` (or local text/PDF tools when needed) and write one Markdown file per source file under `docs/src/`.
   - Reuse existing `docs/src/` files across turns; reopen the original file only to verify facts or resolve gaps, then update the `docs/src/` Markdown file.
2. **Preprocess embedded visuals via `workdir/doc-visuals.py`:**
   - Run `python3 workdir/doc-visuals.py <source> --cache-dir workdir/cache/visuals --ocr-lang eng+fra -o /tmp/<doc-slug>-visuals.md` to filter tiny/banner visuals, deduplicate identical images by SHA-256 hash, run local Tesseract OCR first, and cache Markdown blocks under `workdir/cache/visuals/entries/`.
   - Append or place the generated visual blocks into the corresponding `docs/src/<doc-slug>.md` file.
   - For visuals marked `needs_diagram_review` (sparse OCR text on likely diagrams, charts, or flowcharts), add a concise summary and structured representation (such as Mermaid or key nodes/metrics) only when diagram structure is needed for the task, and cache that output by image SHA-256 so it is not recomputed.
3. **Preserve provenance, separation, and hygiene:**
   - Record source filename, title/type, version or date when available, and page/section/figure references in each `docs/src/*.md` file.
   - Explicitly separate source facts from interpretation, note ambiguities, and never copy secrets or unnecessary personal data.
   - Keep `workdir/cache/` ignored in Git; place sensitive documents in a non-committed directory rather than tracked `docs/src/`.

- **Do not guess silently.** If the spec is ambiguous, choose the simplest option consistent with it, log it in `instructions.md` section 11 (Decision log), and continue. Exception: if the question touches encryption, security, or possible data loss, stop and ask the owner.
- **Never claim something works without running it.** Show the command and its result.
- **Routine commands:** Run `workdir/code-graph.py`, its `workdir/code-graph.ps1` wrapper, and `git status` as needed without asking the owner separately for confirmation. Other workdir tools may also be run as needed. This does not waive rules for possible data loss, network services, spending, publishing, sensitive data, or runtime permission requirements; an agent instruction cannot override a tool approval prompt.
- **Ask the owner before:** adding any dependency that talks to a network service or collects data, changing the encryption format, spending money, publishing anything, or anything listed in the open questions.

## 5. Non-negotiable rules

### Privacy and security

### Correctness

- **Java documentation:** add concise Javadoc to public types and meaningful public APIs, describing purpose, parameters, return values and exceptions where relevant. Add brief comments to complex code only to explain non-obvious intent, invariants, security or concurrency constraints; do not narrate straightforward code or duplicate names in prose.
- **Screen testing evidence:** whenever frontend screens are tested, save one screenshot for each tested screen in `test-results/screenshots/web/` or `test-results/screenshots/android/`. Use stable, descriptive filenames and synthetic fixture data only.

### Product and UI

## 6. Code conventions

- Small, readable functions. Prefer explicit names over comments. Comment the why, not the what.
- No dead code, no commented-out blocks, no TODO without a short note saying what and why.
- Each module has tests next to the code. A bug fix starts with a failing test.

- **Code Graph Workflow (`workdir/code-graph.py`)**

Use `workdir/code-graph.py` and `workdir/cache/code-graph.jsonl` (backed by `~/parsers/*.so` on Linux or `$HOME\parsers\*.dll` on Windows) as a mandatory gate before source exploration:

  1. **Search symbols first:** Before searching source code, run `python3 workdir/code-graph.py query "<regex>"` (optionally `--kind class|method|function|interface|type|element`).
  2. **Outline before reading:** Before reading a source file, run `python3 workdir/code-graph.py outline <repo-relative-path>` and inspect only the relevant line span.
  3. **Do not silently bypass the graph:** Do not use broad `grep`/`rg` searches, full source-file reads, or delegate source exploration before attempting the applicable graph commands. If a command fails or the graph is unavailable, stop and report the failure; use another method only after the owner approves. Text searches or direct reads for string literals, annotations/config values, comments, and files not indexed by the graph are exceptions.
  4. **Keep the cache fresh:**
    - If `workdir/cache/code-graph.jsonl` is missing, run `python3 workdir/code-graph.py build`.
    - After creating, editing, renaming, or deleting source files, run `python3 workdir/code-graph.py update` so line numbers and symbol lists stay accurate.
  5. **Show evidence:** In the final summary, list the graph commands used, or explain why they could not run.

## 7. Git

- Branch from `main` with short-lived branches.
- Use conventional commit messages, such as `feat(api): add endpoint` or `fix(ui): correct validation`.
- One logical change per commit. Mention the ticket ID when relevant.
- Never force-push `main`. Never commit generated build output.
- Follow the component changelog conventions in `instructions.md`.
- When starting a new development on `main`, always perform a `pull` to get the latest code.

## 8. Prerequisites and commands

The Python helpers have been used with Python 3.13.5.

### Windows PowerShell installation

Run PowerShell as your normal user. Install the tools with WinGet, then open a new terminal so updated `PATH` entries are available.

```powershell
winget install --id Git.Git -e
winget install --id Python.Python.3.13 -e
winget install --id OpenJS.NodeJS.LTS -e
winget install --id Microsoft.OpenJDK.21 -e
winget install --id Graphviz.Graphviz -e
winget install --id ImageMagick.ImageMagick -e
winget install --id UB-Mannheim.TesseractOCR -e
winget install --id TheDocumentFoundation.LibreOffice -e
winget install --id oschwartz10612.Poppler -e
winget install --id JohnMacFarlane.Pandoc -e
```

Some WinGet package IDs vary by catalog. If one is unavailable, search for it:

```powershell
winget search poppler
winget search tesseract
winget search imagemagick
winget search libreoffice
```

**Chocolatey alternative**

Install Chocolatey from an elevated PowerShell terminal. Run `Get-ExecutionPolicy`; if it reports `Restricted`, use `RemoteSigned` for the current process or machine, then install Chocolatey:

```powershell
Set-ExecutionPolicy -Scope Process -ExecutionPolicy Bypass
[System.Net.ServicePointManager]::SecurityProtocol =
    [System.Net.ServicePointManager]::SecurityProtocol -bor 3072
iex ((New-Object System.Net.WebClient).DownloadString(
    'https://community.chocolatey.org/install.ps1'
))
```

After installation, reopen an elevated PowerShell terminal and install the prerequisites:

```powershell
choco install git python313 nodejs-lts openjdk21 graphviz imagemagick tesseract libreoffice poppler pandoc -y
```

Chocolatey's package names can change. Search the exact package when an install fails:

```powershell
choco search python313
choco search poppler
choco search tesseract
choco search libreoffice
choco search pandoc
```

Refresh the Chocolatey and system environment variables in the current terminal:

```powershell
refreshenv
```

Verify the native tools:

```powershell
git --version
py -3.13 --version
node --version
npm --version
java -version
dot -V
.\workdir\tesseract.ps1 --version
pdftotext -v
.\workdir\soffice.ps1 --version
pandoc --version
```

For the standard Windows ImageMagick installation, check its version with:

```powershell
Get-ChildItem "$env:ProgramFiles\ImageMagick*\magick.exe" | ForEach-Object { & $_.FullName -version }
```

If `pdftotext` or `pdfimages` is missing after installing Poppler, add its `bin` directory to your user `PATH` and reopen PowerShell.

From the repository root, create the Python environment and install the pinned document packages:

```powershell
py -3.13 -m venv .venv
.\.venv\Scripts\python.exe -m pip install --upgrade pip
.\.venv\Scripts\python.exe -m pip install -r workdir\requirement.txt
```

Install optional document conversion support only if it is needed:

```powershell
.\.venv\Scripts\python.exe -m pip install docling
```

The visual helper uses Poppler, ImageMagick and Tesseract:

```powershell
.\workdir\doc-visuals.ps1 <source> --cache-dir workdir\cache\visuals --ocr-lang eng+fra -o $env:TEMP\<doc-slug>-visuals.md
```

On Windows, use `eng+fra` only when both Tesseract language packs are installed. Check them with:

```powershell
.\workdir\tesseract.ps1 --list-langs
```

The Tesseract wrapper uses `C:\Program Files\Tesseract-OCR\tesseract.exe` (under `%ProgramFiles%`). The visual helper wrapper temporarily adds the standard Tesseract and ImageMagick directories to its child process's `PATH` when needed; it does not change the system or user `PATH`. Direct Python invocation requires both tools on `PATH`. Missing OCR languages and tool failures are reported.

### PowerShell wrappers

From the repository root, the Python helpers can also be run with these wrappers:

```powershell
.\workdir\code-graph.ps1 --help
.\workdir\doc-visuals.ps1 --help
.\workdir\docgen\figures.ps1 <output-dir>
.\workdir\docgen\md2docx.ps1 <template.docx> <input.md> <output.docx>
.\workdir\docgen\docx2pdf.ps1 <input.docx> <output.pdf>
```

Replace the placeholders with actual paths. Arguments and exit codes are passed through to the Python scripts. The wrappers use `python` from `PATH` or the activated virtual environment; set `$env:WORKDIR_PYTHON` to an interpreter's full path to override it. The PDF converter requires a Python installation with LibreOffice's `uno` bindings; it updates the input DOCX before exporting. The figures script generates its own project-specific diagrams.

The LibreOffice wrapper uses `%ProgramFiles%\LibreOffice\program\soffice.com`. The PDF converter wrapper temporarily adds that directory to its child process's `PATH` if `soffice.exe` is otherwise unavailable, without changing the system or user `PATH`. Direct Python invocation requires LibreOffice on `PATH`. For a standard LibreOffice installation, use its bundled Python for UNO:

```powershell
$env:WORKDIR_PYTHON = Join-Path $env:ProgramFiles 'LibreOffice\program\python.exe'
.\workdir\docgen\docx2pdf.ps1 <input.docx> <output.pdf>
Remove-Item Env:\WORKDIR_PYTHON
```

### WSL document build

`workdir/docgen/build.sh` is a POSIX shell script and calls `/usr/bin/python3`; run it from WSL rather than native PowerShell. Enable WSL if needed:

```powershell
wsl --install -d Ubuntu
```

Inside Ubuntu, install the Linux prerequisites and Python environment:

```sh
sudo apt update
sudo apt install python3 python3-venv poppler-utils imagemagick tesseract-ocr \
  tesseract-ocr-eng tesseract-ocr-fra graphviz libreoffice-writer python3-uno

cd /mnt/c/Users/<Windows-user>/Documents/Projets/taskaic
python3 -m venv .venv
.venv/bin/python -m pip install -r workdir/requirement.txt
sh workdir/docgen/build.sh
```

The WSL build requires Markdown files under `docs/src/`; document outputs are written under `docs/`. If `workdir/template.docx` is absent, documents use standard Word styles instead. Its figure generator is specific to its original TDF study and must be adapted before use for a different project.

### Native Windows document build

No native Windows batch build script is provided. Use the individual `md2docx.ps1` and `docx2pdf.ps1` wrappers above with Markdown input. Pass the intended template path even if absent; an absent template produces a standard document.

### Code graph

The code graph is unavailable until `workdir/code-graph.py`, `workdir/cache/code-graph.jsonl` and the parser libraries are present. Do not substitute broad source searches or delegate source exploration while the graph workflow is unavailable.

If the helper is provisioned later, install the Tree-sitter CLI with Node:

```powershell
npm install --global tree-sitter-cli
```

Place Windows `.dll` parser libraries under `$HOME\parsers`, or Linux `.so` parser libraries under `~/parsers` in WSL.

`docling` is optional. Check any tool's network or model-download behavior against the working agreement before using it with source documents.

### Commands

See `instructions.md` for project-specific build, test, run and deployment commands. Keep those commands current.

| Task | Command |
|---|---|
| Rebuild documents on Linux/WSL (DOCX + PDF from `docs/src/*.md`) | `sh workdir/docgen/build.sh` |
| Convert a document on native Windows | `.\workdir\docgen\md2docx.ps1`, then `.\workdir\docgen\docx2pdf.ps1` |
| Code graph | `python3 workdir/code-graph.py query "<regex>"`, `outline <path>`, `update` |
| Query the SonarQube API | `python workdir\sonar_client.py /api/projects/search --param ps=50` |

The SonarQube client performs authenticated GET requests. It reads
`SONARQUBE_TOKEN` from the environment, or from the root `.env` if the
environment variable is unset; use `--env-file` for another file. Do not pass
tokens in command arguments or share them in output. Only use `--base-url`
with a trusted SonarQube server.

## 9. Definition of done

A task is done when:

1. The code works and its tests pass, with the command and result shown.
2. New behavior has tests; bug fixes have a regression test.
3. The non-negotiable rules in section 5 still hold.
4. `instructions.md` is updated if behavior or decisions changed (including section 11).
5. Section 12 (Progress) is updated.
6. Explicitly ask the owner to test and validate the feature, providing what to check and where to find the build or evidence. Merely stating that validation is pending is not a request, and automated tests or earlier feedback do not constitute owner approval. Wait for the owner's explicit validation; commit only after validation and authorization.
7. The change is committed with a clear message and the working tree is clean.

## 10. Handing over between models and harnesses

State lives in files, never only in a chat. Before you stop, for any reason:

1. Update `instructions.md` section 12: what is done, what is in progress, what is next, and any blockers.
2. Log every decision in section 11 with the date and the reason.
3. If feature validation has not been requested, explicitly ask the owner to test and validate it, with actionable review steps and artifacts. Commit only when the owner has explicitly validated the feature and a commit is authorized. Otherwise leave the work uncommitted and say exactly where it stands in section 12.
4. Do not rely on features specific to one harness (slash commands, hooks, memory). If you add something harness-specific, also write the plain-text equivalent here.
5. Keep context small. Link to sections of `instructions.md` instead of copying them.

When you start after another agent, trust the files and the tests over your assumptions. If the code and the spec disagree, tell the owner and log it.

## 11. First steps

Follow the current milestones and next steps in `instructions.md`.

## 12. Testing ##
1. For web and server testing, use Docker to match the same runtime versions as the deployed product.
2. For Android, **remember where the SDK is located.** so you do not run into errors everytime.