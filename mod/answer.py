#!/usr/bin/env python3
"""Interim: record an answer in questions.json and send it to the asking session. Usage: answer.py <id> <kind> <text>"""
import datetime, json, os, subprocess, sys
qid, kind, text = sys.argv[1:4]
path = os.path.join(os.path.dirname(os.path.abspath(__file__)), "questions.json")
qs = json.load(open(path))
q = next(x for x in qs if x["id"] == qid)
if kind == "reopen":
    q.setdefault("history", []).append(q.pop("answer", None)); q["answer"] = None
else:
    q["answer"] = {"kind": kind, "text": text, "at": datetime.datetime.now().astimezone().isoformat(timespec="seconds")}
tmp = path + ".tmp"
json.dump(qs, open(tmp, "w"), indent=2); os.replace(tmp, path)
if kind not in ("later", "reopen") and q.get("from"):
    msg = f'[docket answer] Question {qid} "{q["title"]}" (about {q["ticket"]}): {text}'
    subprocess.Popen(["hc", "send", q["from"], msg], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, start_new_session=True)
