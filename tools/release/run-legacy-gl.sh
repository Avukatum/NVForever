#!/usr/bin/env bash
# NVForever Legacy E006: native hardware OpenGL diagnostic launcher.
# Usage: ./run-legacy-gl.sh [game installation or Data directory]
set -uo pipefail

here="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd -P)" || exit 2
log_dir="${NVF_LEGACY_LOG_DIR:-$HOME/nvforever-legacy-logs}"
mkdir -p -- "$log_dir" || exit 2
log="$(mktemp --suffix=.log "$log_dir/nvforever-legacy-e006-gl-$(date +%Y%m%d-%H%M%S)-XXXXXX")" || exit 2

main() {
    if (( $# > 1 )); then
        printf 'Usage: %s [game installation or Data directory]\n' "$0" >&2
        return 2
    fi
    local game
    game="$(realpath -e -- "${1:-$here/../FalloutNV}")" || return 2
    cd -- "$here" || return 2
    printf 'Legacy E006 hardware GL; log: %s\n' "$log"
    if [[ ! -x ./nvforever-gl || ! -d "$game" || ! -d schemas/fnv || ! -d schemas/nif || ! -f schemas/script/functions.json || ! -f lang/ru.toml ]]; then
        echo 'Missing binary, game directory, schemas, or Russian translation.' >&2
        return 2
    fi
    grep -Fx 'experiment=E006' manifest.txt || return 2
    sha256sum -c SHA256SUMS.txt || return 2
    export NVFOREVER_HOME="$here/test-home-e006"
    mkdir -p -- "$NVFOREVER_HOME" || return 2
    export NVF_REPORTS=0 WGPU_BACKEND=gl WGPU_SETTINGS_PRIO=functionality
    export WGPU_FORCE_FALLBACK_ADAPTER=0 NVF_LEGACY_REQUIRE_HARDWARE_GL=1
    export LIBGL_ALWAYS_SOFTWARE=0
    unset LIBGL_ALWAYS_INDIRECT GALLIUM_DRIVER MESA_LOADER_DRIVER_OVERRIDE WGPU_ADAPTER_NAME
    export NVF_CODE_PAGE=1251 NVF_LANG_DIR="$here/lang" NVF_LEGACY_LANGUAGE=ru
    export NVF_PLAY_SCRIPT_FUNCTIONS="$here/schemas/script/functions.json"
    export RUST_BACKTRACE=full
    export RUST_LOG='info,bevy_render=debug,wgpu_core=debug,wgpu_hal=debug'
    printf 'Game: %s\nProfile: %s\nBackend=gl, quality=low, 1280x800 windowed, ru, FPS on\n' "$game" "$NVFOREVER_HOME"
    exec ./nvforever-gl --play --menu \
        --esm-schema "$here/schemas/fnv" --nif-schema "$here/schemas/nif" \
        --data "$game" --window windowed --size 1280x800 \
        --graphics vanilla --quality low --msaa 1 --upscaler off --frame-generation off --fps
}
main "$@" 2>&1 | tee "$log"
statuses=("${PIPESTATUS[@]}")
if grep -Fq 'quality presets: startup request Low, actual Low' "$log"; then
    quality='Low confirmed by engine startup log'
else
    quality='Low NOT confirmed; inspect startup quality audit in log'
fi
printf '\n%s\nExit code: %s (tee: %s)\nFull log: %s\n' "$quality" "${statuses[0]}" "${statuses[1]}" "$log" | tee -a "$log"
if (( statuses[0] != 0 )); then exit "${statuses[0]}"; fi
exit "${statuses[1]}"
