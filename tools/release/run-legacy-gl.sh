#!/usr/bin/env bash
# NVForever Legacy: native hardware OpenGL diagnostic launcher.
# Usage: ./run-legacy-gl.sh [game installation or Data directory]
set -uo pipefail

here="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd -P)" || exit 2
# Read exactly one canonical experiment identifier before constructing paths.
mapfile -t experiments < <(grep -E '^experiment=' "$here/manifest.txt" 2>/dev/null)
if (( ${#experiments[@]} != 1 )) || [[ ! "${experiments[0]}" =~ ^experiment=E[0-9]{3,}$ ]]; then
    echo 'Invalid or missing experiment in manifest.' >&2
    exit 2
fi
experiment="${experiments[0]#experiment=}"
experiment_lower="${experiment,,}"
# Always store the complete diagnostic log alongside the unpacked executable.
# mktemp creates a unique file even for simultaneous runs in the same second.
log="$(mktemp --suffix=.log "$here/nvforever-legacy-$experiment_lower-$(date +%Y%m%d-%H%M%S)-XXXXXX")" || exit 2

main() {
    if (( $# > 1 )); then
        printf 'Usage: %s [game installation or Data directory]\n' "$0" >&2
        return 2
    fi
    local game
    game="$(realpath -e -- "${1:-$here/../FalloutNV}")" || return 2
    cd -- "$here" || return 2
    printf 'Legacy %s hardware GL; log: %s\n' "$experiment" "$log"
    if [[ ! -x ./nvforever-gl || ! -d "$game" || ! -d schemas/fnv || ! -d schemas/nif || ! -f schemas/script/functions.json || ! -f lang/ru.toml ]]; then
        echo 'Missing binary, game directory, schemas, or Russian translation.' >&2
        return 2
    fi
    grep -Fx "experiment=$experiment" manifest.txt || return 2
    sha256sum -c SHA256SUMS.txt || return 2
    # Older mock fixtures have no source fields; real packages do.
    grep -E '^(source_sha|source_selection)=' manifest.txt || true
    export NVFOREVER_HOME="$here/test-home-$experiment_lower"
    mkdir -p -- "$NVFOREVER_HOME" || return 2
    export NVF_REPORTS=0 WGPU_BACKEND=gl WGPU_SETTINGS_PRIO=functionality
    export WGPU_FORCE_FALLBACK_ADAPTER=0 NVF_LEGACY_REQUIRE_HARDWARE_GL=1
    export LIBGL_ALWAYS_SOFTWARE=0
    unset LIBGL_ALWAYS_INDIRECT GALLIUM_DRIVER MESA_LOADER_DRIVER_OVERRIDE WGPU_ADAPTER_NAME
    export NVF_CODE_PAGE=1251 NVF_LANG_DIR="$here/lang" NVF_LEGACY_LANGUAGE=ru
    export NVF_LEGACY_LANGUAGE_PLUGINS="${NVF_LEGACY_LANGUAGE_PLUGINS:-1}"
    # A comparison deliberately fixes the independent controls for one process.
    # Loading a specific copy avoids menu/Continue spawning a different invocation.
    local -a start=(--menu)
    local mode="${NVF_LEGACY_COMPARE:-}" save="${NVF_LEGACY_SAVE:-}"
    local home="${NVF_LEGACY_HOME_TIMING:-0}" home_save="${NVF_LEGACY_HOME_SAVE:-}"
    if [[ "$home" != 0 && "$home" != 1 ]]; then
        echo 'Use NVF_LEGACY_HOME_TIMING=0 or 1.' >&2; return 2
    fi
    if [[ "$home" == 1 || -n "$home_save" ]]; then
        if [[ "$home" != 1 || -n "$mode" || -n "$save" || "${NVF_RENDERER:-legacy}" != legacy ||
              "$home_save" != /*.nvfsave || ! -f "$home_save" || ! -r "$home_save" ]]; then
            echo 'Home timing requires Legacy, NVF_LEGACY_HOME_TIMING=1 and an absolute readable NVF_LEGACY_HOME_SAVE .nvfsave copy; incompatible with R/L/P/D.' >&2
            return 2
        fi
        printf 'E025 home save_sha256='
        sha256sum < "$home_save" || return 2
        start=(--load "$home_save")
        export NVF_LEGACY_HOME_TIMING=1
        export NVF_LEGACY_GPU_PASSES="${NVF_LEGACY_GPU_PASSES:-0}"
        export NVF_LEGACY_TRANSPARENT_DETAIL="${NVF_LEGACY_TRANSPARENT_DETAIL:-$NVF_LEGACY_GPU_PASSES}"
        export NVF_LEGACY_CREATOR_TRACE=0
    fi
    if [[ -n "$mode" || -n "$save" ]]; then
        case "$mode" in
            R|L|P|D) ;;
            *) echo 'Use NVF_LEGACY_COMPARE=R, L, P or D with NVF_LEGACY_SAVE.' >&2; return 2 ;;
        esac
        if [[ "${NVF_RENDERER:-legacy}" != legacy || "$save" != /*.nvfsave || ! -f "$save" || ! -r "$save" ]]; then
            echo 'Comparison needs Legacy and an absolute path to a readable .nvfsave copy.' >&2
            return 2
        fi
        printf 'E024 comparison=%s save_sha256=' "$mode"
        sha256sum < "$save" || return 2
        start=(--load "$save")
        export NVF_LEGACY_PREMUL_LIT=0 NVF_LEGACY_HOME_TIMING=0
        export NVF_LEGACY_DEPTH=e022 NVF_LEGACY_SEPARATE_LAND=0 NVF_LEGACY_GPU_PASSES=0
        export NVF_LEGACY_LAND=1 NVF_LEGACY_CLASSIC_LIGHT=1 NVF_LEGACY_LIT_BLEND=1
        export NVF_LEGACY_PERF_DETAIL=1 NVF_LEGACY_CREATOR_TRACE=0
        case "$mode" in
            L) export NVF_LEGACY_SEPARATE_LAND=1 ;;
            P) export NVF_LEGACY_GPU_PASSES=1 ;;
            D) export NVF_LEGACY_DEPTH=e023 ;;
        esac
        export NVF_LEGACY_TRANSPARENT_DETAIL="$NVF_LEGACY_GPU_PASSES"
    fi
    export NVF_LEGACY_GPU_PASSES="${NVF_LEGACY_GPU_PASSES:-0}"
    export NVF_LEGACY_TRANSPARENT_DETAIL="${NVF_LEGACY_TRANSPARENT_DETAIL:-$NVF_LEGACY_GPU_PASSES}"
    export NVF_LEGACY_FAST_FALLOFF="${NVF_LEGACY_FAST_FALLOFF:-1}"
    export NVF_RENDERER="${NVF_RENDERER:-legacy}"
    export NVF_LEGACY_PREMUL_LIT="${NVF_LEGACY_PREMUL_LIT:-0}"
    printf 'E025 requested premul_lit=%s home_timing=%s\n' "$NVF_LEGACY_PREMUL_LIT" "$home"
    printf 'Renderer requested: %s\n' "$NVF_RENDERER"
    printf 'Legacy options: language_plugins=%s transparent_detail=%s fast_falloff=%s\n' "$NVF_LEGACY_LANGUAGE_PLUGINS" "$NVF_LEGACY_TRANSPARENT_DETAIL" "$NVF_LEGACY_FAST_FALLOFF"
    export NVF_PLAY_SCRIPT_FUNCTIONS="$here/schemas/script/functions.json"
    export RUST_BACKTRACE=full
    # Keep errors and warnings; full GLSL dumps are opt-in, not part of FPS measurement.
    export RUST_LOG="${RUST_LOG:-info,wgpu_core=warn,wgpu_hal=warn}"
    export NVF_FPS_LOG="${NVF_FPS_LOG:-5}"
    export NVF_LEGACY_PERF_DETAIL="${NVF_LEGACY_PERF_DETAIL:-1}"
    export NVF_LEGACY_DEPTH="${NVF_LEGACY_DEPTH:-e022}"
    export NVF_LEGACY_SEPARATE_LAND="${NVF_LEGACY_SEPARATE_LAND:-1}"
    printf 'E024 requested depth=%s separate_land=%s land=%s classic=%s lit_blend=%s\n' \
        "$NVF_LEGACY_DEPTH" "$NVF_LEGACY_SEPARATE_LAND" "${NVF_LEGACY_LAND:-1}" "${NVF_LEGACY_CLASSIC_LIGHT:-1}" "${NVF_LEGACY_LIT_BLEND:-1}"
    export NVF_LEGACY_INTRO_3D="${NVF_LEGACY_INTRO_3D:-0}"
    export NVF_LEGACY_CREATOR_TRACE="${NVF_LEGACY_CREATOR_TRACE:-1}"
    export NVF_LEGACY_INTRO_TRACE="${NVF_LEGACY_INTRO_TRACE:-1}"
    printf 'PLAY-002 trace=%s\n' "$NVF_LEGACY_INTRO_TRACE"
    printf 'PERF-009 trace=%s\n' "$NVF_LEGACY_CREATOR_TRACE"
    printf 'Diagnostics: RUST_LOG=%s NVF_FPS_LOG=%s NVF_LEGACY_PERF_DETAIL=%s NVF_LEGACY_INTRO_3D=%s NVF_LEGACY_GPU_PASSES=%s\n' \
        "$RUST_LOG" "$NVF_FPS_LOG" "$NVF_LEGACY_PERF_DETAIL" "$NVF_LEGACY_INTRO_3D" "$NVF_LEGACY_GPU_PASSES"
    printf 'Game: %s\nProfile: %s\nBackend=gl, quality=low, 1280x800 windowed, ru, FPS on\n' "$game" "$NVFOREVER_HOME"
    exec ./nvforever-gl --play "${start[@]}" \
        --esm-schema "$here/schemas/fnv" --nif-schema "$here/schemas/nif" \
        --data "$game" --window windowed --size 1280x800 \
        --graphics vanilla --quality low --msaa 1 --upscaler off --frame-generation off --fps
}
main "$@" 2>&1 | tee "$log"
statuses=("${PIPESTATUS[@]}")
printf '\nExit code: %s (tee: %s)\nFull log: %s\n' "${statuses[0]}" "${statuses[1]}" "$log" | tee -a "$log"
if (( statuses[0] != 0 )); then exit "${statuses[0]}"; fi
exit "${statuses[1]}"
