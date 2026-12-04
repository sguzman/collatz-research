# B0-13 — MathematicaMathFun: large-source screening completion

Date: 2026-12-03 local. Source revision f8cd2d6bd96ec6e356c4067e959504919bccf427. All seven remaining canonical paths fetched as text at the pinned revision and screened in code, emitting only bounded summaries. Returned character counts equal manifest byte sizes for each path; blob IDs matched the inventory in the first fetch. This is coverage of accessible serialized text, not complete semantic reconstruction or proof of absence.

| Source | Blob SHA | Manifest bytes / returned characters | Lines | Disposition |
|---|---|---:|---:|---|
| [a_complex_story.nb](https://github.com/sguzman/MathematicaMathFun/blob/f8cd2d6bd96ec6e356c4067e959504919bccf427/wls/a_complex_story.nb) | `851339ffce8ffdf2aece8e933f48814ab7307434` | 200693 | 3623 | No direct marker in serialized notebook text. |
| [complex-algebra.wls](https://github.com/sguzman/MathematicaMathFun/blob/f8cd2d6bd96ec6e356c4067e959504919bccf427/wls/complex-algebra.wls) | `a3ec6c8d85be961bf53c22fee319ebe0e4113962` | 67769 | 1207 | Raw hit at 286 was encoded data; no direct marker outside encoded-looking lines. |
| [complex_visual.wls](https://github.com/sguzman/MathematicaMathFun/blob/f8cd2d6bd96ec6e356c4067e959504919bccf427/wls/complex_visual.wls) | `ed3dd2d6d16aa153a3d1ddb9f5cf4fd4c643786b` | 101534 | 1707 | Raw hit at 360 was encoded data; generic complex plotting. |
| [connections.wls](https://github.com/sguzman/MathematicaMathFun/blob/f8cd2d6bd96ec6e356c4067e959504919bccf427/wls/connections.wls) | `9a6deb1ff09ccdaba053238a4a490da4671a5351` | 2965255 | 49497 | Four raw hits at 18493, 30063, 40763, 41721 were encoded-looking data, not readable expressions. |
| [math.wls](https://github.com/sguzman/MathematicaMathFun/blob/f8cd2d6bd96ec6e356c4067e959504919bccf427/wls/math.wls) | `1499740da2b42271e5dfc0ad253348bdc2a65032` | 316317 | 6017 | Serialized notebook despite extension; weak raw hits at 3938 and 4617 were encoded-looking data. |
| [more-poly-stuff.wls](https://github.com/sguzman/MathematicaMathFun/blob/f8cd2d6bd96ec6e356c4067e959504919bccf427/wls/more-poly-stuff.wls) | `851bf88a7a92da3c3475ede85145b6f576174192` | 126119 | 2158 | Weak raw hit at 1659 was encoded data; polynomial/geometry examples. |
| [pie-charts.wls](https://github.com/sguzman/MathematicaMathFun/blob/f8cd2d6bd96ec6e356c4067e959504919bccf427/wls/pie-charts.wls) | `8488256c1e482fbb2ea0c64090efbcdd97a86ed9` | 117277 | 931 | No direct marker; root duplicate inherits provisional disposition. |

## Method and limits

The scan matched explicit Collatz identifiers and common spelling variants, parity tests, halving/triple-plus-one expressions, cosine/Heaviside selectors and auxiliary iteration/transform terms. A second pass omitted long base64-like lines and checked readable text for direct markers, including some serialized RowBox variants. None of these seven files yielded a confirmed direct Collatz match. Compressed payloads were not decoded; split multiline expressions, unusual identifiers and implicit conceptual connections can escape this method. No Wolfram code executed. Notebook input-cell semantics have not been exhaustively reconstructed. All seven paths are provisionally no-direct-match, not definitively irrelevant. The root pie-charts.wls exact duplicate inherits that disposition.

## Coverage

All 133/133 paths in the pinned MathematicaMathFun snapshot have an initial disposition. Priority 25: 21 substantive candidates, one cross-repository duplicate, three excluded/ambiguous. Non-priority 108: 16 confirmed/related, four adjacent/parked, 81 provisional no-direct-match, five exact duplicate pointers, two administrative. All five duplicate pointers now have canonical dispositions. All 25 dedicated collatz-junk research paths also have initial dispositions. These are path counts, not independent ideas or verified experiments.

Next: review remaining public article/portfolio/math-research sources against pinned inventories, reconcile overlaps and provenance, then assemble historical coverage report and proposed research campaigns for owner approval. No original campaign authorized.
