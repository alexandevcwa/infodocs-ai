#!/usr/bin/env bash
set -euo pipefail

# Variables requeridas (provistas por docker-compose.yml)
: "${POSTGRES_USER:?POSTGRES_USER is required}"
: "${POSTGRES_DB:?POSTGRES_DB is required}"
: "${APP_DB_NAME:?APP_DB_NAME is required}"
: "${APP_DB_USER:?APP_DB_USER is required}"
: "${APP_DB_PASSWORD:?APP_DB_PASSWORD is required}"

echo "Iniciando configuración de base de datos '${APP_DB_NAME}' y usuario '${APP_DB_USER}'..."

# 1. Crear el usuario de aplicación (sin privilegios de superuser) si no existe
psql -v ON_ERROR_STOP=1 \
  --username "$POSTGRES_USER" \
  --dbname "$POSTGRES_DB" \
  -v app_user="$APP_DB_USER" \
  -v app_pass="$APP_DB_PASSWORD" <<-'EOSQL'
  SELECT format(
    'CREATE ROLE %I WITH LOGIN PASSWORD %L NOSUPERUSER NOCREATEDB NOCREATEROLE NOINHERIT',
    :'app_user',
    :'app_pass'
  )
  WHERE NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = :'app_user')
  \gexec
EOSQL

# 2. Crear la base de datos si no existe (propiedad del usuario administrador)
psql -v ON_ERROR_STOP=1 \
  --username "$POSTGRES_USER" \
  --dbname "$POSTGRES_DB" \
  -v app_db="$APP_DB_NAME" \
  -v admin_user="$POSTGRES_USER" <<-'EOSQL'
  SELECT format(
    'CREATE DATABASE %I OWNER %I ENCODING ''UTF8''',
    :'app_db',
    :'admin_user'
  )
  WHERE NOT EXISTS (SELECT 1 FROM pg_database WHERE datname = :'app_db')
  \gexec
EOSQL

# 3. Habilitar extensiones y configurar permisos de la base de datos y del esquema public
psql -v ON_ERROR_STOP=1 \
  --username "$POSTGRES_USER" \
  --dbname "$APP_DB_NAME" \
  -v app_db="$APP_DB_NAME" \
  -v app_user="$APP_DB_USER" \
  -v admin_user="$POSTGRES_USER" <<-'EOSQL'
  -- Habilitar pgvector
  CREATE EXTENSION IF NOT EXISTS vector;

  -- Restringir acceso público a la base de datos
  SELECT format('REVOKE ALL ON DATABASE %I FROM PUBLIC', :'app_db') \gexec
  SELECT format('GRANT CONNECT, TEMPORARY ON DATABASE %I TO %I', :'app_db', :'app_user') \gexec

  -- Permisos sobre el esquema public
  SELECT format('GRANT USAGE, CREATE ON SCHEMA public TO %I', :'app_user') \gexec

  -- Permisos sobre objetos existentes en public
  SELECT format('GRANT ALL PRIVILEGES ON ALL TABLES IN SCHEMA public TO %I', :'app_user') \gexec
  SELECT format('GRANT ALL PRIVILEGES ON ALL SEQUENCES IN SCHEMA public TO %I', :'app_user') \gexec
  SELECT format('GRANT ALL PRIVILEGES ON ALL FUNCTIONS IN SCHEMA public TO %I', :'app_user') \gexec

  -- Permisos por defecto para futuros objetos creados por el admin o por el usuario de app
  SELECT format('ALTER DEFAULT PRIVILEGES FOR ROLE %I IN SCHEMA public GRANT ALL ON TABLES TO %I', :'admin_user', :'app_user') \gexec
  SELECT format('ALTER DEFAULT PRIVILEGES FOR ROLE %I IN SCHEMA public GRANT ALL ON SEQUENCES TO %I', :'admin_user', :'app_user') \gexec
  SELECT format('ALTER DEFAULT PRIVILEGES FOR ROLE %I IN SCHEMA public GRANT ALL ON FUNCTIONS TO %I', :'admin_user', :'app_user') \gexec
EOSQL

echo "Base de datos '${APP_DB_NAME}' y usuario '${APP_DB_USER}' configurados correctamente."
