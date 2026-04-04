#!/bin/bash
# Carga las variables del archivo .env que está en la misma carpeta
if [ -f .env ]; then
    set -a            # Exporta automáticamente todas las variables definidas
    source .env
    set +a
fi

# Ejecuta el binario de Rust
./target/release/claw "$@"