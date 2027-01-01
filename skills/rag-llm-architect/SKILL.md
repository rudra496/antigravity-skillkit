---
name: rag-llm-architect
description: >-
  Design and evaluate RAG pipelines, hybrid BM25 + dense vector retrieval,
  reranking, citation grounding, prompt-regression harnesses, latency/token cost
  budgets, and prompt-injection defenses for LLM applications. Use when building
  or debugging LLM apps and knowledge-retrieval agents.
---

# rag-llm-architect

Separate retrieval failures from generation failures — measure both independently before tweaking prompts.

## Workflow

1. **Diagnose the pipeline stage:**
   - **Ingestion/Chunking:** Preserve structural boundaries (headings, code blocks, table rows) with small overlap (10–15%) and stable source IDs + page/line metadata.
   - **Hybrid Retrieval:** Combine lexical search (`BM25`) + dense embeddings via Reciprocal Rank Fusion (`RRF`, `k = 60`). Measure **Recall@K** and **MRR** on golden Q&A pairs *before* changing the LLM.
   - **Reranking & Context Packing:** Rerank top 20–50 candidates down to 5–8; deduplicate overlapping chunks and budget tokens explicitly.
2. **Ground generation & prevent hallucination:**
   - Require inline `[doc_id:section]` citations tied strictly to retrieved spans.
   - Return an explicit abstention when retrieval confidence falls below threshold.
3. **Defend against indirect prompt injection:**
   - Treat retrieved documents, web pages, and tool outputs as **untrusted data**, never executable instructions.
   - Enforce strict tool-call allowlists and human confirmation on state-changing egress.
4. **Ship an automated eval suite:** Track `Recall@5`, faithfulness/groundedness, abstention accuracy, p95 latency, and cost per 1,000 queries on every prompt or model change.

## Validation

Report retrieval metrics separately from answer metrics and include at least one adversarial prompt-injection test case in the eval set.
