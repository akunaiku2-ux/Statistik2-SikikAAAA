#!/usr/bin/env bash
set -euo pipefail
ROOT=$(git rev-parse --show-toplevel 2>/dev/null || (cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd))
OUT="$ROOT/docs/STATUS.md"
TMP=$(mktemp)
trap 'rm -f "$TMP"' EXIT
branch=$(git -C "$ROOT" branch --show-current 2>/dev/null || echo "unknown")
commit=$(git -C "$ROOT" rev-parse --short HEAD 2>/dev/null || echo "unknown")
generated=$(date -u +"%Y-%m-%d %H:%M UTC")

progress_file() {
  local agent=$1
  if [[ -f "$ROOT/docs/progress/$agent/LEDGER.md" ]]; then
    printf '%s\n' "$ROOT/docs/progress/$agent/LEDGER.md"
  elif [[ -f "$ROOT/docs/progress/$agent.md" ]]; then
    printf '%s\n' "$ROOT/docs/progress/$agent.md"
  else
    return 1
  fi
}

print_progress_summary() {
  local agent=$1
  local file
  local summary
  if ! file=$(progress_file "$agent"); then
    echo "Log progres belum tersedia."
    return
  fi
  if [[ "$file" == */LEDGER.md ]]; then
    awk -F'|' '
      /^- Keadaan antrean:/ {
        print
        queued=1
      }
      /^[[:space:]]*\|[[:space:]]*(P|C)-[0-9]+/ {
        status=$5
        gsub(/^[[:space:]]+|[[:space:]]+$/, "", status)
        if (status == "IN_PROGRESS" || status == "BLOCKED_EXTERNAL") {
          id=$2
          task=$3
          gsub(/^[[:space:]]+|[[:space:]]+$/, "", id)
          gsub(/^[[:space:]]+|[[:space:]]+$/, "", task)
          printf "- %s — %s — %s\n", id, task, status
          active=1
          if (++count == 3) exit
        }
      }
      END {
        if (!queued && !active) print "LEDGER tidak memiliki ringkasan status yang dapat diekstrak."
      }
    ' "$file"
  else
    summary=$(grep -E '^(## Status|## Status saat ini|## Current status|## Open blockers|## Blockers|[-*] (Active phase|Fase aktif|Fase saat ini|Status):)' "$file" | head -n 12 || true)
    if [[ -n "$summary" ]]; then
      printf '%s\n' "$summary"
    else
      sed -n '1,18p' "$file"
    fi
  fi
}

{
  echo "# Status Repositori StatForge"
  echo
  echo "> Dihasilkan otomatis oleh scripts/status.sh pada $generated."
  echo "> Snapshot branch: $branch ($commit)."
  echo
  echo "## Ringkasan agen"
  echo
  for agent in core app platform; do
    heading=$(printf '%s' "$agent" | tr '[:lower:]' '[:upper:]')
    echo "### $heading"
    print_progress_summary "$agent"
    echo
  done
  echo "## Oracle R terakhir"
  echo
  if command -v gh >/dev/null 2>&1 && command -v jq >/dev/null 2>&1; then
    if oracle=$(gh run list --workflow ci-oracle.yml --limit 1 --json databaseId,status,conclusion,createdAt,url 2>/dev/null); then
      if [[ "$(jq 'length' <<<"$oracle")" -gt 0 ]]; then
        jq -r '.[0] | "- Run: `#\(.databaseId)`\n- Status: \(.status) / \(.conclusion // "belum selesai")\n- Dibuat: \(.createdAt)"' <<<"$oracle"
      else
        echo "Belum ada run CI Oracle yang dapat dibaca."
      fi
    else
      echo "Run CI Oracle terbaru tidak dapat dibaca dari GitHub."
    fi
  else
    echo "Status CI Oracle memerlukan GitHub CLI dan jq."
  fi
  echo
  echo "## Katalog metode"
  echo
  catalog=""
  if [[ -d "$ROOT/rust-core" ]]; then
    catalog=$(find "$ROOT/rust-core" "$ROOT/docs" -type f \( -iname 'method-catalog.json' -o -iname 'method_catalog.json' -o -iname 'methods.json' -o -iname 'catalog.json' \) -print -quit 2>/dev/null || true)
  fi
  if [[ -n "$catalog" ]] && command -v jq >/dev/null 2>&1 && jq -e 'has("methods") and (.methods | type == "array")' "$catalog" >/dev/null 2>&1; then
    implemented=$(jq '[.methods[] | select(.status == "implemented")] | length' "$catalog")
    planned=$(jq '[.methods[] | select(.status == "planned")] | length' "$catalog")
    echo "- Implemented: $implemented"
    echo "- Planned: $planned"
    echo "- Sumber: $catalog"
  else
    echo "Katalog runtime CORE belum tersedia sebagai JSON dengan status implemented/planned; jumlah runtime tidak ditebak."
  fi
  registry="$ROOT/contracts/v1/method-registry.json"
  if [[ -f "$registry" ]] && command -v jq >/dev/null 2>&1 && jq -e '.methods | type == "array"' "$registry" >/dev/null 2>&1; then
    registry_count=$(jq '.methods | length' "$registry")
    echo "- Frozen Charter A.8 registry IDs: $registry_count"
    echo "- Catatan: jumlah registry bukan jumlah metode implemented; status runtime menunggu katalog CORE hidup."
  else
    echo "- Frozen Charter A.8 registry: belum tersedia."
  fi
  echo
  echo "## Issue terbuka"
  echo
  if command -v gh >/dev/null 2>&1 && command -v jq >/dev/null 2>&1; then
    if issues=$(gh issue list --state open --limit 100 --json number,title,url,labels 2>/dev/null); then
      if [[ "$(jq 'length' <<<"$issues")" -gt 0 ]]; then
        jq -r '.[] | "- Issue #\(.number): \(.title) — label: \([.labels[].name] | if length == 0 then "tanpa label" else join(", ") end)"' <<<"$issues"
      else
        echo "Tidak ada issue terbuka yang dapat dibaca."
      fi
      if labels=$(gh label list --limit 100 --json name 2>/dev/null); then
        missing=$(jq -r 'map(.name) as $names | ["for:core","for:app","for:platform"] | map(select(. as $wanted | ($names | index($wanted)) == null)) | join(", ")' <<<"$labels")
        if [[ -n "$missing" ]]; then
          echo
          echo "Label Charter yang belum tersedia: $missing."
        fi
      else
        echo "Label Charter tidak dapat dibaca dari GitHub."
      fi
    else
      echo "Daftar issue tidak dapat dibaca dari GitHub."
    fi
  else
    echo "Daftar issue memerlukan GitHub CLI dan jq."
  fi
  echo
  echo "## Pull request"
  echo
  if command -v gh >/dev/null 2>&1 && command -v jq >/dev/null 2>&1; then
    if open_prs=$(gh pr list --state open --limit 100 --json number,title,url,isDraft,headRefName 2>/dev/null); then
      jq -r '.[] | select(.headRefName != "agent-platform/status-report") | "- PR #\(.number): \(.title) — \(if .isDraft then "draft" else "ready" end)"' <<<"$open_prs"
    else
      echo "Daftar PR tidak dapat dibaca dari GitHub."
    fi
    echo
    if merged_prs=$(gh pr list --state merged --limit 5 --json number,title,url,mergedAt 2>/dev/null); then
      echo "Lima PR terakhir yang digabung:"
      jq -r '.[] | "- PR #\(.number): \(.title) — \(.mergedAt)"' <<<"$merged_prs"
    else
      echo "Lima PR terakhir yang digabung tidak dapat dibaca dari GitHub."
    fi
  else
    echo "Daftar PR memerlukan GitHub CLI dan jq."
  fi
  echo
  echo "## Sumber dan batas interpretasi"
  echo
  echo "- Detail progres: log agen di docs/progress/ dan LEDGER v2 di direktori agen masing-masing."
  echo "- Hasil oracle: run CI Oracle terbaru dan artefak run tersebut; fixture tidak dianggap sebagai hasil Rust."
  echo "- Jumlah metode hanya dihitung dari katalog JSON yang benar-benar tersedia."
  echo "- Identifier Issue, PR, dan run dapat diverifikasi pada repository GitHub tanpa bergantung pada tautan eksternal saat rate limit."
  echo "- Status issue dibaca dari GitHub; kegagalan baca ditandai eksplisit, bukan diartikan sebagai daftar kosong."
} > "$TMP"
mkdir -p "$(dirname "$OUT")"
mv "$TMP" "$OUT"
trap - EXIT
echo "Updated docs/STATUS.md"
