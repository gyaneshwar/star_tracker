---
name: star-tracker-visual-cards
description: "Star Tracker response gate: turn every non-greeting response into the normal answer first, then a dyslexia-friendly inline html-preview visual Card on a black theme with a BeeLine reading gradient, STE 80% text, an S/M/L size tag, and an SVG diagram of the flow, architecture, or modules. Use on every response and summary; overrides the user-scope visual-cards Card-only rule."
---

# star-tracker-visual-cards

Project override of the user-scope `visual-cards` skill. Apply it to every non-greeting response:
write the normal agent answer first, then append exactly one `html-preview` Card. A greeting or a
one-line fact stays one chat line with no Card. Every summary Card contains a diagram. Never send a
Card alone and never skip the Card on a substantive answer; a response without its Card is
incomplete.

## Card rules

- Wrap the Card in an `html-preview` fenced block: one `<style>` plus one `<section class="card">`.
- Black theme (`#0B0F17`), `Atkinson Hyperlegible` with Verdana/Tahoma fallback, 18px body, 1.7
  line-height, high contrast.
- STE 80% text: short sentences, common words, one idea per line.
- BeeLine reading: body text lines carry the `.beeline` class so the left-to-right gradient
  repeats on every line; numbered points get the gradient from the template's list rule.
- Lead with a `size-tag`: `S` for a short answer, `M` for the standard summary, `L` for a
  multi-part or architecture change.
- Add a `🎯 Hub:` line for the central idea, then numbered points (`① ② …`) with short
  explanations; mark implications with `→ so`.
- Every Card contains one inline SVG `figure` with an `aria-label` and a `figcaption` diagramming
  the answer's flow, architecture, or modules.
- End the Card with a `legend` line naming the symbols and reading settings.
- Output order: normal answer (Markdown) first, then the Card, then nothing.

## Template

````markdown
```html-preview
<style>
  .card{--bg:#0B0F17;--paper:#111827;--ink:#E5E7EB;--muted:#94A3B8;--line:#334155;--hub-stroke:#818CF8;
    --bee-1:#67E8F9;--bee-2:#A5B4FC;--bee-3:#F0ABFC;--bee-4:#FDE68A;
    box-sizing:border-box;margin:0 auto;max-width:68ch;padding:1.4rem 1.5rem;background:var(--bg);color:var(--ink);
    font-family:"Atkinson Hyperlegible","Verdana","Tahoma",sans-serif;font-size:18px;line-height:1.7;
    letter-spacing:.02em;word-spacing:.04em;text-align:left;border-radius:16px}
  .card *{box-sizing:border-box}
  .card h2{font-size:1.45rem;line-height:1.3;margin:.4em 0 .6em;font-weight:700;color:#F8FAFC}
  .card p{margin:.5em 0}
  .card code{background:#1E293B;border:1px solid #334155;border-radius:6px;padding:.05em .3em;font-size:.92em;color:#BAE6FD;-webkit-text-fill-color:currentColor}
  .card .size-tag{display:inline-block;font-weight:700;font-size:.85rem;border-radius:999px;padding:.1em .8em;background:#1E293B;border:2px solid #64748B;color:#E2E8F0}
  .card .hub{background:#1E1B4B;border:2px solid var(--hub-stroke);border-radius:14px;padding:.7em 1em;font-size:1.05rem;color:#E0E7FF}
  .card .answer{font-weight:700}
  .card figure{margin:1em 0;background:var(--paper);border:2px solid var(--line);border-radius:16px;padding:1em 1em .6em}
  .card figure svg{width:100%;height:auto;display:block}
  .card figcaption{color:var(--muted);font-size:.84rem;margin-top:.45em}
  .card ol.points{list-style:none;margin:.5em 0 0;padding:0;display:grid;gap:.5em}
  .card ol.points li{display:grid;grid-template-columns:2em 1fr;align-items:start}
  .card .n{font-weight:700;color:#A5B4FC}
  .card .so{font-weight:700;color:#7DD3FC}
  .card .legend{font-size:.84rem;color:var(--muted);border-top:2px solid var(--line);margin-top:1.8em;padding-top:.8em}
  .card .beeline,.card ol.points > li > span:last-child{background-image:linear-gradient(90deg,var(--bee-1) 0%,var(--bee-2) 35%,var(--bee-3) 70%,var(--bee-4) 100%);
    background-size:100% 1.7em;background-repeat:repeat-y;
    -webkit-background-clip:text;background-clip:text;color:transparent;-webkit-text-fill-color:transparent}
  .card .so,.card .n,.card .beeline span,.card ol.points li > span:last-child span{-webkit-text-fill-color:currentColor}
</style>
<section class="card">
<span class="size-tag">M · Standard</span>
<h2>Title</h2>
<p class="hub">🎯 <strong>Hub:</strong> central idea.</p>
<p class="answer beeline">One-sentence answer.</p>
<ol class="points">
  <li><span class="n">①</span><span><strong>Step</strong> <span class="so">→ so</span> what it means.</span></li>
  <li><span class="n">②</span><span><strong>Step</strong> <span class="so">→ so</span> what it means.</span></li>
</ol>
<figure>
<svg viewBox="0 0 900 170" role="img" aria-label="Diagram description">
  <defs>
    <marker id="arr" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="8" markerHeight="8" orient="auto-start-reverse">
      <path d="M0,0 L10,5 L0,10 z" fill="#1D4ED8"/>
    </marker>
  </defs>
  <line x1="280" y1="78" x2="322" y2="78" stroke="#1D4ED8" stroke-width="2.5" marker-end="url(#arr)"/>
  <g font-size="15" font-weight="700" fill="#1E3A8A" text-anchor="middle">
    <rect x="20" y="34" width="260" height="88" rx="14" fill="#DBEAFE" stroke="#1D4ED8" stroke-width="3"/>
    <text x="150" y="72">Node A</text>
    <text x="150" y="94" font-size="12.5" fill="#475569">detail</text>
    <rect x="330" y="34" width="260" height="88" rx="14" fill="#DBEAFE" stroke="#1D4ED8" stroke-width="3"/>
    <text x="460" y="72">Node B</text>
    <text x="460" y="94" font-size="12.5" fill="#475569">detail</text>
  </g>
</svg>
<figcaption>One-line diagram caption.</figcaption>
</figure>
<p class="legend"><strong>Legend</strong> · 🎯 Hub = central idea · ① ② = Pointer Chain (→ so = implication) · <strong>Reading</strong> · BeeLine gradient per line on black · Atkinson Hyperlegible 18px</p>
</section>
```
````
