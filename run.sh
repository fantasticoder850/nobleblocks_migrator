#!/bin/bash

# NobleBlocks Data Migration Script
# This script runs the migration tool with proper environment setup

echo "NobleBlocks Data Migration Tool"
echo "==============================="

# Check if .env file exists
if [ ! -f ".env" ]; then
    echo "ERROR: .env file not found!"
    echo "Please create a .env file with the following content:"
    echo ""
    echo "OLD_DATABASE_URL=postgresql://postgres:postgres@127.0.0.1:6500/nobleblocks_db"
    echo "NEW_DATABASE_URL=postgresql://postgres:postgres@127.0.0.1:5432/nobleblocks_new"
    echo ""
    exit 1
fi

# Load environment variables
export $(cat .env | grep -v '^#' | xargs)

echo "Old Database: $OLD_DATABASE_URL"
echo "New Database: $NEW_DATABASE_URL"
echo ""

# Check if both databases are accessible
echo "Testing database connections..."

# Test old database
if ! psql "$OLD_DATABASE_URL" -c "SELECT 1;" > /dev/null 2>&1; then
    echo "ERROR: Cannot connect to old database at $OLD_DATABASE_URL"
    echo "Please ensure the old database is running and accessible."
    exit 1
fi

# Test new database
if ! psql "$NEW_DATABASE_URL" -c "SELECT 1;" > /dev/null 2>&1; then
    echo "ERROR: Cannot connect to new database at $NEW_DATABASE_URL"
    echo "Please ensure the new database is running and accessible."
    exit 1
fi

echo "Database connections successful!"
echo ""

# Run the migration
echo "Starting migration process..."
cargo run

echo ""
echo "Migration completed!"
