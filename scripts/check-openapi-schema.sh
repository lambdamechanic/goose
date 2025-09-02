#!/usr/bin/env bash
set -e

# Check if OpenAPI schema is up-to-date
# This script generates the OpenAPI schema and compares it with the committed version

echo "🔍 Checking OpenAPI schema is up-to-date..."

# Check if the generated schema differs from the committed version
echo "🔍 Comparing generated schema with committed version..."
if ! git diff --exit-code ui/desktop/openapi.json ui/desktop/src/api/; then
  echo ""
  echo "❌ OpenAPI schema is out of date!"
  echo ""
  echo "The generated OpenAPI schema differs from the committed version."
  echo "This usually means that API types were added or modified without updating the schema."
  echo ""
  echo "To fix this issue:"
  echo "1. Run 'just generate-openapi' locally"
  echo "2. Commit the changes to ui/desktop/openapi.json and ui/desktop/src/api/"
  echo "3. Push your changes"
  echo ""
  echo "Changes detected:"
  git diff ui/desktop/openapi.json ui/desktop/src/api/
  exit 1
fi

# Check if Rust types in goose-tui need regeneration
echo "🔍 Checking if Rust OpenAPI types need regeneration..."
if [ -f ui/desktop/openapi.json ]; then
  # Try to build goose-tui to ensure types are generated correctly
  if ! cargo check -p goose-tui --quiet; then
    echo ""
    echo "❌ Rust OpenAPI types need regeneration!"
    echo ""
    echo "The Rust types in goose-tui failed to build, likely due to outdated generated types."
    echo ""
    echo "To fix this issue:"
    echo "1. Run 'just generate-openapi' to update the OpenAPI schema"
    echo "2. Run 'cargo build -p goose-tui' to regenerate the Rust types"
    echo "3. Commit any changes"
    echo ""
    exit 1
  fi
else
  echo ""
  echo "⚠️  Warning: OpenAPI schema not found at ui/desktop/openapi.json"
  echo "Run 'just generate-openapi' to generate the schema first"
  echo ""
fi

echo "✅ OpenAPI schema is up-to-date"
