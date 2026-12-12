#!/usr/bin/env bash
# Regenerates compat/fixtures with the PHP package (laravel-notification-channels/pushover, the
# version in compat/php/composer.lock) and fails if they differ from the committed ones. The Rust
# tests in tests/compat.rs replay the same cases.
#
# Usage: compat/run.sh            (needs PHP 8.3+ with the exif extension, and Composer)
#   COMPOSER_CMD   how to run Composer (default: composer)
#   PHP_CMD        how to run PHP (default: php)
set -euo pipefail

ROOT=$(cd "$(dirname "$0")/.." && pwd)
COMPOSER_CMD=${COMPOSER_CMD:-composer}
PHP_CMD=${PHP_CMD:-php}

cd "$ROOT"
$COMPOSER_CMD --working-dir=compat/php install --no-interaction --no-progress --quiet
$PHP_CMD compat/php/generate.php

if ! git diff --exit-code -- compat/fixtures || [ -n "$(git ls-files --others --exclude-standard compat/fixtures)" ]; then
	echo "FAIL: the PHP package no longer produces the committed fixtures (see the diff above)." >&2
	exit 1
fi
echo "ok: the fixtures match the PHP package"
