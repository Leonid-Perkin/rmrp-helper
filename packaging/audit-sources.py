"""Compare the exported built-in catalog with its public references, offline app unaffected."""
import csv
import hashlib
import html
import json
from pathlib import Path
import re
import subprocess
import sys
import time
from urllib.parse import urlparse


def normalize(s):
    return " ".join(s.casefold().split())


def compact(s):
    return re.sub(r"[\s\u200b•]+", "", s.casefold())


def fetch(url, file):
    parsed = urlparse(url)
    if parsed.scheme != "https" or parsed.netloc not in ("forum.rmrp.ru", "docs.google.com"):
        raise ValueError(url)
    if "--cached" in sys.argv:
        return parse(file)
    response = subprocess.run(["curl", "--max-time", "20", "--max-filesize", "12000000",
                               "-sS", "-o", file, "-w", "%{http_code}", url],
                              capture_output=True, text=True)
    time.sleep(1)
    if response.returncode or response.stdout != "200":
        return response.stdout, "", ""
    return parse(file)


def parse(file):
    raw = file.read_bytes()
    text = raw.decode("utf8", errors="replace")
    blocks = re.findall(r'<div class="bbWrapper">(.*?)</article>', text, re.S)
    body = normalize(html.unescape(re.sub(r"<[^>]*>", " ", " ".join(blocks))))
    return "200", hashlib.sha256(raw).hexdigest(), body


catalog = json.loads(Path(sys.argv[1]).read_text())["dataset"]
out = Path(sys.argv[2])
unresolved = []
with (out / "sources.csv").open("w") as docs, (out / "sanctions.csv").open("w") as entries:
    pages = csv.writer(docs, lineterminator="\n")
    rows = csv.writer(entries, lineterminator="\n")
    pages.writerow(["docId", "url", "http", "html_sha256", "articles", "full_text_matches", "fields"])
    rows.writerow(["stableId", "docId", "num", "article_match", "field_match", "compact_article_and_field", "field_sha256"])
    for doc in catalog["documents"]:
        group = [a for a in catalog["articles"] if a["docId"] == doc["id"]]
        status, digest, body = fetch(doc["url"], Path(sys.argv[3]) / (doc["id"] + ".html"))
        matches = fields = 0
        compact_body = compact(body)
        for article in group:
            found = bool(body) and normalize(article["text"]) in body
            matches += found
            field = article["punishment"].strip()
            if field:
                fields += 1
                same = compact(article["text"]) in compact_body and compact(field) in compact(article["text"])
                if not same:
                    unresolved.append(article["stableId"])
                rows.writerow([article["stableId"], doc["id"], article["num"], int(found),
                               int(normalize(field) in body), int(same), hashlib.sha256(field.encode()).hexdigest()])
        pages.writerow([doc["id"], doc["url"], status, digest, len(group), matches, fields])
        docs.flush()
        entries.flush()

(out / "unresolved.txt").write_text("\n".join(sorted(unresolved)) + "\n")
