# Echo — connectivity and contract test

Status: implemented adapter; no recognition engine required.

- Port: 8765
- Health: GET /health
- Operation: POST /echo (raw UTF-8 text, text/plain; charset=utf-8)
- Response: text and source_sha256

From the repository root:

```sh
python adapters/echo/server.py
```

Alternatively use Start service in the workbench, which calls the configured Python interpreter. Select echo, check service/contract, and invoke using the Language source. Use extracted text in Language to complete the round trip. This tests transport and integration independently of language analysis and recognition models.
