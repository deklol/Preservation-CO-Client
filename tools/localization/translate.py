"""Offline inference only. Rust owns decoding, protected tokens and patch generation."""
import json
import os
from pathlib import Path
import sys
import time

import ctranslate2
import sentencepiece

directory = Path(sys.argv[1])
jobs = json.loads((directory / "jobs.json").read_text(encoding="utf-8"))
destination = directory / "translations.json"
completed = json.loads(destination.read_text(encoding="utf-8")) if destination.exists() else {}
model = next(Path("/opt/argos").rglob("model.bin")).parent
sp_path = next(Path("/opt/argos").rglob("sentencepiece.model"))
sp = sentencepiece.SentencePieceProcessor(model_file=str(sp_path))
translator = ctranslate2.Translator(str(model), device="cpu", compute_type="int8", intra_threads=4, inter_threads=1)
pending = [text for text in jobs if text not in completed]
started = time.monotonic()
for offset in range(0, len(pending), 32):
    batch = pending[offset:offset + 32]
    results = translator.translate_batch([sp.encode(s, out_type=str) for s in batch], beam_size=2, max_decoding_length=256)
    for source, result in zip(batch, results):
        completed[source] = sp.decode(result.hypotheses[0]).replace("▁", " ")
    temporary = destination.with_suffix(".tmp")
    temporary.write_text(json.dumps(completed, ensure_ascii=False, indent=2), encoding="utf-8")
    os.replace(temporary, destination)
    print(f"Translated {min(offset+32, len(pending))}/{len(pending)} segments ({time.monotonic()-started:.0f}s)", flush=True)
