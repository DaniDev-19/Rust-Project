-- Migración 0002: tabla de usuarios para autenticación con JWT.
-- sqlx ejecuta las migraciones una sola vez y registra la versión y el
-- checksum en la tabla interna `_sqlx_migrations`.
-- El correo se guarda siempre en minúsculas desde el código de la aplicación,
-- por eso el UNIQUE sobre `email` es suficiente para evitar duplicados.
CREATE TABLE IF NOT EXISTS usuarios (
    id BIGSERIAL PRIMARY KEY,
    nombre VARCHAR(120) NOT NULL,
    email VARCHAR(254) NOT NULL UNIQUE,
    -- Cadena PHC que produce argon2 (incluye algoritmo, parámetros, salt y hash).
    password_hash VARCHAR(255) NOT NULL,
    creado_en TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    actualizado_en TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
