#!/usr/bin/env bash
set -euo pipefail

repo=$(gh repo view --json nameWithOwner --jq .nameWithOwner)
dir=$(dirname "$0")

gh api --method PATCH "repos/$repo" --input "$dir/repository.json" > /dev/null
gh api --method PUT "repos/$repo/private-vulnerability-reporting" > /dev/null
echo "settings: applied"

# Each ruleset is matched by its file name, so applying again updates it in place.
for file in "$dir"/rulesets/*.json; do
    name=$(basename "$file" .json)
    id=$(gh api "repos/$repo/rulesets" --jq ".[] | select(.name == \"$name\") | .id")

    if [ -n "$id" ]; then
        gh api --method PUT "repos/$repo/rulesets/$id" --input "$file" > /dev/null
        echo "ruleset $name: updated"
    else
        gh api --method POST "repos/$repo/rulesets" --input "$file" > /dev/null
        echo "ruleset $name: created"
    fi
done
