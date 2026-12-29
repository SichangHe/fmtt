"""Check that a LaTeX formatter never changes the PDF and is idempotent.

Usage: check_pdf.py CORPUS WORK NAME -- COMMAND...
COMMAND reads LaTeX on stdin and writes the formatted text to stdout.
CORPUS/index.tsv lists `id<TAB>main file<TAB>engine<TAB>...`.
The compiled originals are kept in WORK/base and reused by later runs.
Papers are untrusted: shell escape is off, and time and memory are limited.
Prints only failures and a summary; writes WORK/NAME.tsv.
Fails if a PDF changed or a text was not stable, or if nothing was compared.
`timeout` and `no-base-pdf` prove nothing.
"""

import concurrent.futures as cf
import fcntl
import hashlib
import os
import re
import resource
import shutil
import subprocess
import sys
from pathlib import Path

N_WORKER = 8
COMPILE_TIMEOUT_S = 90
FORMAT_TIMEOUT_S = 60
MEM_LIMIT_BYTES = 6 << 30
ENGINES = {"latex", "pdflatex", "xelatex", "lualatex"}
TEX_ENV = {
    **os.environ,
    "SOURCE_DATE_EPOCH": "1000000000",
    "FORCE_SOURCE_DATE": "1",
    "openin_any": "a",
    "openout_any": "p",
}


def limit():
    os.nice(19)
    resource.setrlimit(resource.RLIMIT_AS, (MEM_LIMIT_BYTES, MEM_LIMIT_BYTES))


def compile_pdf(folder: Path, main: str, engine: str) -> Path | None:
    """Run the engine twice, so references settle. Errors in the paper are allowed.
    Raises `subprocess.TimeoutExpired`: a PDF that is there then may be half done.
    """
    main_path = folder / main
    for _ in range(2):
        subprocess.run(
            [engine, "-interaction=batchmode", "-no-shell-escape", main_path.name],
            cwd=main_path.parent,
            env=TEX_ENV,
            stdin=subprocess.DEVNULL,
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
            timeout=COMPILE_TIMEOUT_S,
            preexec_fn=limit,
        )
    if engine == "latex":
        dvi2pdf = ["dvipdfmx", "-q", main_path.with_suffix(".dvi").name]
        subprocess.run(dvi2pdf, cwd=main_path.parent, env=TEX_ENV, timeout=COMPILE_TIMEOUT_S, preexec_fn=limit, stderr=subprocess.DEVNULL)
    pdf = main_path.with_suffix(".pdf")
    return pdf if pdf.exists() else None


def pdf_digest(pdf: Path) -> str:
    """Digest of the PDF without the ID, which depends on the folder name."""
    data = re.sub(rb"/ID\s*\[.*?\]", b"", pdf.read_bytes(), flags=re.S)
    return hashlib.sha256(data).hexdigest()


def page_digests(pdf: Path) -> list[str]:
    """Digests of all pages drawn at 60 dpi."""
    out = pdf.parent / "_pages"
    shutil.rmtree(out, ignore_errors=True)
    out.mkdir()
    subprocess.run(["pdftoppm", "-r", "60", str(pdf), str(out / "p")], timeout=120, preexec_fn=limit, stderr=subprocess.DEVNULL)
    digests = [hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(out.iterdir())]
    shutil.rmtree(out)
    return digests


def run_formatter(command: list[str], source: bytes) -> bytes | None:
    try:
        done = subprocess.run(command, input=source, capture_output=True, timeout=FORMAT_TIMEOUT_S, preexec_fn=limit)
    except subprocess.TimeoutExpired:
        return None
    return done.stdout if done.returncode == 0 else None


def check_paper(corpus: Path, work: Path, name: str, command: list[str], row: list[str]) -> tuple[str, str, str]:
    """Return the paper's id, its verdict and a detail."""
    paper, main, engine = row[:3]
    engine = engine if engine in ENGINES else "pdflatex"
    base, new = work / "base" / paper, work / name / paper
    done_mark = base / "_done"
    if not done_mark.exists():
        shutil.rmtree(base, ignore_errors=True)
        shutil.copytree(corpus / paper, base, ignore_dangling_symlinks=True)
        (base / main).with_suffix(".pdf").unlink(missing_ok=True)
        try:
            compile_pdf(base, main, engine)
        except subprocess.TimeoutExpired:
            return paper, "timeout", "original"
        done_mark.touch()
    base_pdf = (base / main).with_suffix(".pdf")
    if not base_pdf.exists():
        return paper, "no-base-pdf", ""
    shutil.rmtree(new, ignore_errors=True)
    shutil.copytree(corpus / paper, new, ignore_dangling_symlinks=True)
    (new / main).with_suffix(".pdf").unlink(missing_ok=True)
    notes = []
    for tex in sorted(new.rglob("*.tex")):
        source = tex.read_bytes()
        once = run_formatter(command, source)
        if once is None:
            notes.append(f"refused {tex.relative_to(new)}")
            continue
        if run_formatter(command, once) != once:
            notes.append(f"not idempotent {tex.relative_to(new)}")
        tex.write_bytes(once)
    detail = "; ".join(notes)
    try:
        new_pdf = compile_pdf(new, main, engine)
    except subprocess.TimeoutExpired:
        return paper, "timeout", "; ".join(["formatted", *notes])
    if new_pdf is None:
        return paper, "PDF-LOST", detail
    if pdf_digest(new_pdf) == pdf_digest(base_pdf):
        return paper, "same-bytes", detail
    if page_digests(new_pdf) == page_digests(base_pdf):
        return paper, "same-pixels", detail
    return paper, "PDF-CHANGED", detail


def main():
    split = sys.argv.index("--")
    corpus, work, name = Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve(), sys.argv[3]
    command = sys.argv[split + 1 :]
    rows = [line.split("\t") for line in (corpus / "index.tsv").read_text().splitlines()]
    rows = [row for row in rows if len(row) >= 3 and (corpus / row[0] / row[1]).is_file()]
    work.mkdir(parents=True, exist_ok=True)
    lock = (work / "_lock").open("w")
    try:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
    except BlockingIOError:
        sys.exit(f"Another check uses {work}: give each its own.")
    results = []
    with cf.ThreadPoolExecutor(N_WORKER) as pool:
        futures = [pool.submit(check_paper, corpus, work, name, command, row) for row in rows]
        for future in cf.as_completed(futures):
            results.append(future.result())
    results.sort()
    (work / f"{name}.tsv").write_text("".join("\t".join(r) + "\n" for r in results))
    counts = {}
    for paper, verdict, detail in results:
        counts[verdict] = counts.get(verdict, 0) + 1
        if detail or verdict not in {"same-bytes", "same-pixels", "no-base-pdf"}:
            print(paper, verdict, detail[:300])
    print(name, counts)
    if not counts.keys() & {"same-bytes", "same-pixels", "PDF-CHANGED", "PDF-LOST"}:
        sys.exit("Nothing was compared.")
    if counts.keys() & {"PDF-CHANGED", "PDF-LOST"} or any("not idempotent" in r[2] for r in results):
        sys.exit(1)


main()
