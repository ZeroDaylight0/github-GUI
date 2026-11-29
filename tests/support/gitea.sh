#!/usr/bin/env bash
# Starts Gitea in Docker over HTTPS with its own certificate authority, creates a user and
# a token, and prints the variables the Rust integration test reads (src-tauri/tests/gitea.rs).
#
#   eval "$(tests/support/gitea.sh)"
#   (cd src-tauri && cargo test --test gitea -- --nocapture)
set -euo pipefail

PORT="${GITEA_PORT:-3443}"
IMAGE="${GITEA_IMAGE:-gitea/gitea:1.22}"
DIR="${GITEA_DIR:-$(mktemp -d)}"
CERTS="$DIR/certs"
mkdir -p "$CERTS"

# A real chain (CA + server certificate), as a company would have: rustls refuses a
# self-signed CA certificate used directly as the server's certificate.
openssl req -x509 -newkey rsa:2048 -nodes -days 2 -subj "/CN=Grafit Test CA" \
  -keyout "$CERTS/ca.key" -out "$CERTS/ca.pem" 2>/dev/null
openssl req -newkey rsa:2048 -nodes -subj "/CN=localhost" \
  -keyout "$CERTS/key.pem" -out "$CERTS/server.csr" 2>/dev/null
printf "subjectAltName=DNS:localhost,IP:127.0.0.1\nbasicConstraints=CA:FALSE\nkeyUsage=digitalSignature,keyEncipherment\nextendedKeyUsage=serverAuth\n" >"$CERTS/server.ext"
openssl x509 -req -in "$CERTS/server.csr" -CA "$CERTS/ca.pem" -CAkey "$CERTS/ca.key" -CAcreateserial \
  -days 2 -extfile "$CERTS/server.ext" -out "$CERTS/cert.pem" 2>/dev/null
chmod -R a+rX "$CERTS"

docker rm -f grafit-gitea >/dev/null 2>&1 || true
docker run -d --name grafit-gitea -p "$PORT:$PORT" \
  -e GITEA__security__INSTALL_LOCK=true \
  -e GITEA__server__PROTOCOL=https \
  -e GITEA__server__HTTP_PORT="$PORT" \
  -e GITEA__server__DOMAIN=localhost \
  -e GITEA__server__ROOT_URL="https://localhost:$PORT/" \
  -e GITEA__server__CERT_FILE=/certs/cert.pem \
  -e GITEA__server__KEY_FILE=/certs/key.pem \
  -e GITEA__database__DB_TYPE=sqlite3 \
  -e GITEA__service__DISABLE_REGISTRATION=true \
  -e GITEA__repository__DEFAULT_BRANCH=main \
  -v "$CERTS:/certs:ro" \
  "$IMAGE" >/dev/null

for _ in $(seq 90); do
  if curl -sf --cacert "$CERTS/ca.pem" "https://localhost:$PORT/api/v1/version" >/dev/null; then break; fi
  sleep 2
done
curl -sf --cacert "$CERTS/ca.pem" "https://localhost:$PORT/api/v1/version" >/dev/null || {
  docker logs grafit-gitea >&2
  exit 1
}

docker exec -u git grafit-gitea gitea admin user create --username grafit --password 'Grafit-test-1' \
  --email grafit@example.com --admin --must-change-password=false >/dev/null
TOKEN="$(docker exec -u git grafit-gitea gitea admin user generate-access-token \
  --username grafit --token-name integration --scopes all --raw | tail -n1)"

echo "export GRAFIT_GITEA_HOST=localhost:$PORT"
echo "export GRAFIT_GITEA_TOKEN=$TOKEN"
echo "export GRAFIT_GITEA_CA=$CERTS/ca.pem"
