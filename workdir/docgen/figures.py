#!/usr/bin/env python3
"""Generate the figures of the TDF study documents into docs/src/img.

Graphviz ('dot') renders the diagrams; matplotlib renders charts and cover visuals.
Usage: figures.py <output-dir>
"""
import math
import os
import random
import subprocess
import sys

import matplotlib

matplotlib.use("Agg")
import matplotlib.pyplot as plt  # noqa: E402

PURPLE, RED, ORANGE, GREY, LIGHT = "#4A2483", "#D7132A", "#EF7D00", "#6B6B6B", "#F2EEF7"
FONT = "DejaVu Sans"


def dot(out_dir, name, source):
    subprocess.run(["dot", "-Tpng", "-Gdpi=200", "-o", os.path.join(out_dir, f"{name}.png")],
                   input=source.encode(), check=True)


COMMON = f'''
  graph [fontname="{FONT}", fontsize=11, bgcolor="white", pad=0.2, nodesep=0.35, ranksep=0.45];
  node  [fontname="{FONT}", fontsize=10, shape=box, style="rounded,filled", fillcolor="{LIGHT}", color="{PURPLE}", penwidth=1.2];
  edge  [fontname="{FONT}", fontsize=8.5, color="{GREY}", arrowsize=0.7];
'''


def architecture(out):
    dot(out, "architecture", f'''digraph G {{ rankdir=LR; {COMMON}
  user [label="TDF users\\n(browser)", shape=oval, fillcolor="white"];
  tibco [label="TIBCO EMS / BW\\n(SAP, PLM flows)", shape=oval, fillcolor="white"];
  subgraph cluster_ocp {{ label="OpenShift (OCP) / Docker"; color="{GREY}"; style="dashed"; fontcolor="{GREY}";
    ng [label="tdf-ng\\nApache httpd 2.4 + mod_auth_mellon\\nAngular 18 SPA"];
    api [label="tdf-api\\nSpring Boot 2.6.2 / Java 17\\nREST /api/v1..v3", fillcolor="#E4DAF0"];
    neo [label="Neo4j 4.4\\n+ APOC 4.4.0.1", shape=cylinder, fillcolor="#FDE7D0", color="{ORANGE}"];
  }}
  sso [label="Airbus SSO\\n(SAML IdP)", shape=oval, fillcolor="white"];
  mule [label="MuleSoft API\\n(Active Directory)", shape=oval, fillcolor="white"];
  nas [label="NAS_NEXTT\\nfile share", shape=folder, fillcolor="white"];
  user -> ng [label="HTTPS"];
  ng -> sso [label="SAML", style=dashed];
  ng -> api [label="/tdf/api → /api/v1\\nHTTP Basic"];
  tibco -> api [label="JSON imports,\\n/tdfFile requests"];
  api -> neo [label="Bolt 7687\\nSDN 6.2 / driver 4.3.6", color="{ORANGE}", fontcolor="{ORANGE}"];
  api -> tibco [label="JMS replies", style=dashed];
  api -> mule [label="health, LDAP", style=dashed];
  api -> nas [label="XML / CSV files"];
}}''')


def backend_layers(out):
    dot(out, "backend_layers", f'''digraph G {{ rankdir=TB; {COMMON} node [width=2.4];
  ctrl [label="Controllers (30)\\nREST, @PreAuthorize USER"];
  svc [label="Services\\nimport · export (CSV, XML) · reference data"];
  q [label="ImportThreadManager\\nin-memory StatusActionQueue (Semaphore = 1)", fillcolor="#FDE7D0", color="{ORANGE}"];
  repo [label="Reactive SDN repositories (26)\\n~110 @Query + derived queries"];
  cy [label="CypherQueryExecutor (Neo4jClient)\\n22 .cyp files + Cypher DSL builders"];
  ftl [label="FreeMarker templates\\nACT · CCT · PCT · CIRA · MMH"];
  neo [label="Neo4j 4.4", shape=cylinder, fillcolor="#FDE7D0", color="{ORANGE}"];
  jms [label="TIBCO JMS", shape=oval, fillcolor="white"];
  ctrl -> svc; ctrl -> q [label="async jobs"]; q -> svc;
  svc -> repo; svc -> cy; svc -> ftl; svc -> jms [style=dashed];
  repo -> neo [label=".block()"]; cy -> neo;
  {{rank=same; repo; cy; ftl}}
}}''')


def data_model(out):
    dot(out, "data_model", f'''digraph G {{ rankdir=LR; {COMMON} node [shape=ellipse, width=0.9];
  Revision [fillcolor="#E4DAF0", penwidth=2];
  MSN [fillcolor="#FDE7D0", color="{ORANGE}"];
  Family; Model; Version; FPC; Infoset; DataModule; ECP; Authority; ClimaticCondition; Group; Prepost;
  CsnIsn; Equipment; Installation; MMH; Optional; User; Role; StatusAction;
  Model -> Family [label="DEFINED_BY"]; Version -> Model [label="DEFINED_BY"];
  FPC -> Version [label="DEFINED_BY"]; MSN -> FPC [label="DEFINED_BY"];
  Infoset -> DataModule [label="CONTAINS"]; DataModule -> Revision [label="REVISED"];
  ECP -> Revision [label="REVISED"]; Revision -> Version [label="DEFINED_BY"];
  Revision -> Revision [label="NEXT · PRE · POST · COVERS"];
  Revision -> Authority [label="APPROVED_BY"]; Revision -> ClimaticCondition [label="IS_APPLICABLE"];
  Revision -> Group [label="IS_APPLICABLE"]; Revision -> CsnIsn [label="IS_APPLICABLE"];
  Revision -> Equipment [label="EQUIPED_WITH"]; Revision -> Installation [label="EQUIPED_WITH"];
  Revision -> MMH [label="CONTAINS"];
  MSN -> Revision [label="IS_APPLICABLE\\n{{sbStatus, sbIncorporationDate}}", color="{ORANGE}", fontcolor="{ORANGE}"];
  Equipment -> MSN [label="IS_APPLICABLE"]; Installation -> MSN [label="IS_APPLICABLE"];
  CsnIsn -> MSN [label="IS_APPLICABLE\\n{{publicationEffectivity, conf…}}"];
  CsnIsn -> Prepost [label="PRE / POST"]; CsnIsn -> DataModule [label="PRE / POST"];
  Group -> Prepost [label="IS_APPLICABLE {{nature}}"]; Optional -> Optional [label="PROHIBITED"];
  User -> Role [label="HAS_ROLE"]; User -> StatusAction [label="IMPORTED · TRIGGERED"];
}}''')


def import_flow(out):
    dot(out, "import_flow", f'''digraph G {{ rankdir=LR; {COMMON}
  tibco [label="TIBCO", shape=oval, fillcolor="white"];
  ctl [label="Import controller\\n/api/v2|v3/import/*"];
  sa [label="StatusAction node\\n(status: In Queue)"];
  q [label="StatusActionQueue\\n(in-memory, one API instance)", fillcolor="#FDE7D0", color="{ORANGE}"];
  tm [label="ImportThreadManager\\n@Scheduled fixedDelay = 1 ms\\nSemaphore(1)"];
  svc [label="ImportService\\nper-record lookups\\nsaveAll per phase"];
  neo [label="Neo4j", shape=cylinder, fillcolor="#FDE7D0", color="{ORANGE}"];
  jms [label="JMS reply\\n(status, errors)", shape=oval, fillcolor="white"];
  tibco -> ctl [label="JSON ≤ 5 MB"]; ctl -> sa [label="save"]; ctl -> q [label="enqueue"];
  ctl -> tibco [label="HTTP 200/202", style=dashed];
  tm -> q [label="blocking take"]; tm -> svc [label="one job at a time"];
  svc -> neo [label="N × (find + save)\\nauto-commit"]; svc -> sa [label="DONE / ERROR"];
  svc -> jms;
}}''')


def workshop(out):
    dot(out, "workshop_process", f'''digraph G {{ rankdir=LR; {COMMON} node [width=1.6]; graph [nodesep=0.25, ranksep=0.35];
  s0 [label="Station 0\\nPreparation\\n(tooling, inputs,\\nagent guide)", fillcolor="white"];
  s1 [label="Station 1\\nBootstrap\\nread guide · build · test\\nfill instructions.md"];
  v1 [label="Owner review", shape=diamond, fillcolor="#FDE7D0", color="{ORANGE}"];
  s2 [label="Station 2\\nAnalysis\\nspecs · tickets ·\\nNeo4j code study"];
  s3 [label="Station 3\\nSynthesis\\nissues · plan ·\\nuser stories · stress tests"];
  s4 [label="Station 4\\nDelivery\\nDOCX/PDF from template"];
  v2 [label="Owner review", shape=diamond, fillcolor="#FDE7D0", color="{ORANGE}"];
  s0 -> s1 -> v1 -> s2;
  s2 -> s3 [constraint=false]; s3 -> s4 -> v2;
  {{rank=same; s0; s3}} {{rank=same; s1; s4}} {{rank=same; v1; v2}}
  v1 -> s1 [label="corrections", style=dashed]; v2 -> s3 [label="corrections", style=dashed];
}}''')


def priority_matrix(out, actions):
    fig, ax = plt.subplots(figsize=(8.2, 5.4), dpi=200)
    ax.set_facecolor("white")
    ax.axvspan(0.5, 1.5, ymin=0.5, ymax=1, color="#E9F5E9", zorder=0)
    ax.text(0.55, 3.38, "Quick wins", color="#2E7D32", fontsize=9, fontweight="bold")
    jitter = {}
    for code, complexity, gain, label in actions:
        key = (complexity, gain)
        offset = jitter.get(key, 0)
        jitter[key] = offset + 1
        x = complexity + (offset % 3 - 1) * 0.22
        y = gain + (offset // 3) * 0.22 - 0.1
        color = RED if gain >= 3 else ORANGE if gain >= 2 else GREY
        ax.scatter(x, y, s=420, color=color, alpha=0.85, edgecolor="white", zorder=3)
        ax.text(x, y, code, ha="center", va="center", color="white", fontsize=7.5, fontweight="bold", zorder=4)
    ax.set_xlim(0.5, 3.5)
    ax.set_ylim(0.5, 3.5)
    ax.set_xticks([1, 2, 3], ["Low", "Medium", "High"])
    ax.set_yticks([1, 2, 3], ["Low", "Medium", "High"])
    ax.set_xlabel("Implementation complexity", fontname=FONT)
    ax.set_ylabel("Expected performance gain", fontname=FONT)
    ax.grid(True, color="#DDDDDD", linestyle=":")
    for side in ("top", "right"):
        ax.spines[side].set_visible(False)
    fig.tight_layout()
    fig.savefig(os.path.join(out, "priority_matrix.png"))
    plt.close(fig)


def cover(out, name, seed, hub_label):
    """Abstract graph visual in corporate colours (1004x738 like the template placeholder)."""
    rnd = random.Random(seed)
    fig = plt.figure(figsize=(10.04, 7.38), dpi=100)
    ax = fig.add_axes([0, 0, 1, 1])
    ax.set_xlim(0, 10.04)
    ax.set_ylim(0, 7.38)
    ax.axis("off")
    fig.patch.set_facecolor("#F7F5FA")
    nodes = [(rnd.uniform(0.4, 9.6), rnd.uniform(0.4, 7.0)) for _ in range(70)]
    hubs = nodes[:6]
    for x, y in nodes:
        for hx, hy in sorted(hubs, key=lambda h: math.dist(h, (x, y)))[:2]:
            ax.plot([x, hx], [y, hy], color=PURPLE, alpha=0.18, lw=1)
    for i, (x, y) in enumerate(nodes):
        color = [PURPLE, RED, ORANGE][i % 3]
        size = 900 if i < 6 else rnd.uniform(40, 160)
        ax.scatter(x, y, s=size, color=color, alpha=0.9 if i < 6 else 0.6, edgecolor="white", lw=1.5, zorder=3)
    ax.text(9.7, 0.35, hub_label, ha="right", va="bottom", fontsize=22, color=PURPLE, fontname=FONT,
            fontweight="bold", alpha=0.85)
    fig.savefig(os.path.join(out, name), format="jpg", pil_kwargs={"quality": 92})
    plt.close(fig)


ACTIONS = [
    ("A1", 1, 3, "Indexes / constraints"), ("A2", 1, 2, "Logging level"), ("A3", 1, 2, "Queue polling & PCT bug"),
    ("A4", 2, 3, "Batch PCT export"), ("A5", 2, 3, "Targeted relationship writes"),
    ("A6", 3, 3, "Set-based imports (UNWIND)"), ("A7", 2, 2, "Transaction per chunk"),
    ("A8", 1, 1, "Parameterised Cypher"), ("A9", 2, 3, "Rewrite heavy CSV queries"),
    ("A10", 2, 2, "Streaming XML"), ("A11", 1, 1, "Driver tuning"), ("A12", 2, 2, "Parallel read-only jobs"),
    ("A13", 3, 2, "Neo4j 5.26 / SDN 7"), ("A14", 3, 1, "Imperative stack"), ("A15", 1, 2, "Observability"),
]

if __name__ == "__main__":
    target = sys.argv[1]
    os.makedirs(target, exist_ok=True)
    architecture(target)
    backend_layers(target)
    data_model(target)
    import_flow(target)
    workshop(target)
    priority_matrix(target, ACTIONS)
    cover(target, "cover_study.jpg", 7, "Neo4j · TDF")
    cover(target, "cover_workshop.jpg", 11, "AI-assisted workshop")
