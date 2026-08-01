#!/usr/bin/env bash
set -euo pipefail

APP_NAME="cumassh"
REPO="${CUMASSH_REPO:-bitrifecta/cumassh}"
INSTALL_DIR="${INSTALL_DIR:-/usr/local/bin}"
EXECUTABLE_PATH="${INSTALL_DIR}/${APP_NAME}"
CUMASSH_VERSION="${CUMASSH_VERSION:-latest}"
FORCE_INSTALL="${FORCE_INSTALL:-false}"

RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
PURPLE='\033[0;35m'
NC='\033[0m'

TMP_DIR=""

usage() {
  printf "${PURPLE}cumassh Installation Script${NC}\n\n"
  printf "Usage:\n"
  printf "  Latest release:      ${GREEN}bash install/unix.sh${NC}\n"
  printf "  Specific version:    ${GREEN}CUMASSH_VERSION=v0.1.0 bash install/unix.sh${NC}\n"
  printf "  Force reinstall:     ${GREEN}FORCE_INSTALL=true bash install/unix.sh${NC}\n"
  printf "  Custom install dir:  ${GREEN}INSTALL_DIR=/opt/bin bash install/unix.sh${NC}\n\n"
  printf "Pipe install:\n"
  printf "  ${GREEN}curl -fsSL https://raw.githubusercontent.com/${REPO}/main/install/unix.sh | bash${NC}\n\n"
  printf "Environment variables:\n"
  printf "  CUMASSH_VERSION  Version tag to install, or latest (default: latest)\n"
  printf "  FORCE_INSTALL    Skip overwrite prompts (default: false)\n"
  printf "  INSTALL_DIR      Destination directory (default: /usr/local/bin)\n"
  printf "  CUMASSH_REPO     GitHub owner/repo override (default: bitrifecta/cumassh)\n"
}

info() {
  printf "${YELLOW}%s${NC}\n" "$1"
}

success() {
  printf "${GREEN}%s${NC}\n" "$1"
}

fail() {
  printf "${RED}%s${NC}\n" "$1" >&2
  exit 1
}

cleanup() {
  if [ -n "$TMP_DIR" ] && [ -d "$TMP_DIR" ]; then
    rm -rf "$TMP_DIR"
  fi
}

require_command() {
  if ! command -v "$1" >/dev/null 2>&1; then
    fail "Required command not found: $1"
  fi
}

detect_target() {
  local os
  local arch
  local target_os
  local target_arch

  os="$(uname -s | tr '[:upper:]' '[:lower:]')"
  arch="$(uname -m | tr '[:upper:]' '[:lower:]')"

  case "$os" in
    darwin) target_os="apple-darwin" ;;
    linux) target_os="unknown-linux-gnu" ;;
    *) fail "Unsupported operating system: $os" ;;
  esac

  case "$arch" in
    x86_64 | amd64) target_arch="x86_64" ;;
    arm64 | aarch64) target_arch="aarch64" ;;
    *) fail "Unsupported CPU architecture: $arch" ;;
  esac

  printf "%s-%s" "$target_arch" "$target_os"
}

fetch_latest_version() {
  curl -fsSL "https://api.github.com/repos/${REPO}/releases/latest" \
    | awk -F '"' '/"tag_name":/ {print $4; exit}'
}

resolve_version() {
  if [ "$CUMASSH_VERSION" = "latest" ]; then
    info "Fetching latest cumassh release..."
    CUMASSH_VERSION="$(fetch_latest_version)"
    if [ -z "$CUMASSH_VERSION" ]; then
      fail "Failed to resolve latest release for ${REPO}"
    fi
  else
    info "Using requested cumassh version: ${CUMASSH_VERSION}"
  fi

  success "Installing cumassh ${CUMASSH_VERSION}"
}

sha256_file() {
  if command -v shasum >/dev/null 2>&1; then
    shasum -a 256 "$1" | awk '{print $1}'
    return
  fi

  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "$1" | awk '{print $1}'
    return
  fi

  return 1
}

verify_checksum() {
  local archive="$1"
  local checksum_file="$2"
  local expected
  local actual

  if [ ! -f "$checksum_file" ]; then
    info "No checksum file downloaded; skipping checksum verification."
    return
  fi

  expected="$(awk '{print $1}' "$checksum_file")"
  actual="$(sha256_file "$archive" || true)"

  if [ -z "$actual" ]; then
    info "No SHA-256 tool found; skipping checksum verification."
    return
  fi

  if [ "$expected" != "$actual" ]; then
    fail "Checksum mismatch for downloaded archive."
  fi

  success "Checksum verified."
}

download_release() {
  local target="$1"
  local archive_name="${APP_NAME}-${CUMASSH_VERSION}-${target}.tar.gz"
  local release_url="https://github.com/${REPO}/releases/download/${CUMASSH_VERSION}/${archive_name}"
  local archive_path="${TMP_DIR}/${archive_name}"
  local checksum_path="${archive_path}.sha256"

  info "Downloading ${archive_name}..."
  curl -fL "$release_url" --progress-bar --output "$archive_path"

  if curl -fsSL "${release_url}.sha256" --output "$checksum_path"; then
    verify_checksum "$archive_path" "$checksum_path"
  else
    info "Checksum asset not available for ${archive_name}."
  fi

  tar -xzf "$archive_path" -C "$TMP_DIR"

  if [ ! -f "${TMP_DIR}/${APP_NAME}" ]; then
    fail "Archive did not contain expected binary: ${APP_NAME}"
  fi

  chmod +x "${TMP_DIR}/${APP_NAME}"
}

should_use_sudo() {
  local parent_dir

  if [ "$(id -u)" -eq 0 ]; then
    return 1
  fi

  if [ -d "$INSTALL_DIR" ] && [ ! -w "$INSTALL_DIR" ]; then
    return 0
  fi

  parent_dir="$(dirname "$INSTALL_DIR")"
  if [ ! -d "$INSTALL_DIR" ] && [ ! -w "$parent_dir" ]; then
    return 0
  fi

  if [ -e "$EXECUTABLE_PATH" ] && [ ! -w "$EXECUTABLE_PATH" ]; then
    return 0
  fi

  return 1
}

run_install_command() {
  if should_use_sudo; then
    require_command sudo
    sudo "$@"
  else
    "$@"
  fi
}

check_existing_install() {
  if ! command -v "$APP_NAME" >/dev/null 2>&1; then
    return
  fi

  printf "${YELLOW}Existing cumassh detected: ${NC}"
  "$APP_NAME" --version 2>/dev/null || printf "unknown\n"

  if [ "$FORCE_INSTALL" = "true" ]; then
    success "FORCE_INSTALL=true, continuing."
    return
  fi

  if [ ! -t 0 ]; then
    info "Running without an interactive stdin; continuing with reinstall."
    return
  fi

  printf "${YELLOW}Overwrite existing installation? [y/N]: ${NC}"
  read -r response
  case "$response" in
    [yY] | [yY][eE][sS]) ;;
    *) success "Installation cancelled."; exit 0 ;;
  esac
}

install_binary() {
  local source_path="${TMP_DIR}/${APP_NAME}"
  local backup_path=""

  info "Installing ${APP_NAME} to ${EXECUTABLE_PATH}..."
  run_install_command mkdir -p "$INSTALL_DIR"

  if [ -f "$EXECUTABLE_PATH" ]; then
    backup_path="${EXECUTABLE_PATH}.backup.$$"
    run_install_command mv "$EXECUTABLE_PATH" "$backup_path"
  fi

  if ! run_install_command install -m 755 "$source_path" "$EXECUTABLE_PATH"; then
    if [ -n "$backup_path" ] && [ -f "$backup_path" ]; then
      run_install_command mv "$backup_path" "$EXECUTABLE_PATH"
    fi
    fail "Failed to install ${APP_NAME}."
  fi

  if [ -n "$backup_path" ] && [ -f "$backup_path" ]; then
    run_install_command rm -f "$backup_path"
  fi
}

main() {
  case "${1:-}" in
    -h | --help | help)
      usage
      exit 0
      ;;
  esac

  printf "${PURPLE}Installing cumassh - SSH TUI client${NC}\n\n"

  require_command curl
  require_command tar
  require_command awk

  local target
  target="$(detect_target)"
  success "Detected target: ${target}"

  TMP_DIR="$(mktemp -d)"
  resolve_version
  check_existing_install
  download_release "$target"
  install_binary

  printf "\n${GREEN}cumassh was installed successfully to:${NC} %s\n" "$EXECUTABLE_PATH"
  info "Verifying installation..."
  "$EXECUTABLE_PATH" --version
}

trap cleanup EXIT
main "$@"
