# NobleBlocks Data Migrator

A standalone tool for migrating user and post data from the old NobleBlocks database to the new database schema.

## Overview

This tool handles the migration of user and post data between different database schemas, with intelligent field mapping and comprehensive error handling.

## Features

- **Environment-based Configuration**: Database URLs loaded from `.env` file
- **Schema Mapping**: Intelligent mapping between old and new database schemas
- **Idempotent**: Safe to run multiple times (skips existing records)
- **Error Handling**: Continues migration even if individual records fail
- **Progress Logging**: Shows progress every 100 records
- **Connection Testing**: Validates database connections before starting

## Setup

### Prerequisites

1. Rust toolchain installed
2. Both old and new databases running and accessible
3. PostgreSQL client libraries

### Installation

```bash
# Clone or download the project
cd nobleblocks_migrator

# Install dependencies
cargo build
```

### Configuration

1. Edit the `.env` file to set your database URLs:

```env
# Database Configuration
OLD_DATABASE_URL=postgresql://postgres:postgres@127.0.0.1:6500/nobleblocks_db
NEW_DATABASE_URL=postgresql://postgres:postgres@127.0.0.1:5432/nobleblocks_new
```

2. Ensure both databases are running and accessible

## Usage

### Run Migration

```bash
# Run the migration
cargo run

# Or build and run
cargo build --release
./target/release/migrate
```

### Environment Variables

The tool reads the following environment variables from the `.env` file:

- `OLD_DATABASE_URL`: Connection string for the source database
- `NEW_DATABASE_URL`: Connection string for the target database

## Data Mapping

### User Migration

| Old Field | New Field | Transformation |
|-----------|-----------|----------------|
| first_name + middle_name + second_name | name | Combined with spaces |
| gender (Option<i16>) | gender (i16) | Default to 0 if None |
| country + city | location | Combined as "city, country" |
| degree (Vec<Uuid>) | degree (String) | UUIDs joined with commas |
| web_site | website | Direct mapping |
| telegram_id (i64) | telegram_id (String) | Converted to string |
| role_* booleans | is_* booleans | Direct mapping |
| about_me | bio | Direct mapping |
| expand_about_me | expanded_bio | Direct mapping |

### Post Migration

| Old Field | New Field | Transformation |
|-----------|-----------|----------------|
| description | content | Direct mapping |
| hashtags (Vec<String>) | category_ids (Vec<Uuid>) | Convert strings to UUIDs |
| shower_type | visibility | Direct mapping |
| count_* | count_* | Direct mapping with defaults |

## Safety Features

- **Duplicate Prevention**: Checks for existing records before insertion
- **User Validation**: Verifies user exists before migrating posts
- **Individual Record Transactions**: Each record is inserted individually
- **Detailed Error Reporting**: Comprehensive logging of failures
- **Progress Tracking**: Shows migration progress

## Logging

The tool uses structured logging with the following levels:

- `INFO`: General progress and status updates
- `WARN`: Non-critical issues (e.g., skipping existing records)
- `ERROR`: Migration failures for individual records

## Error Handling

- Individual record failures don't stop the entire migration
- Detailed error logging for failed records
- Summary reporting of successful vs failed migrations
- Database connection validation before starting

## Example Output

```
Starting NobleBlocks data migration
=====================================
Connected to old database: postgresql://postgres:postgres@127.0.0.1:6500/nobleblocks_db
Connected to new database: postgresql://postgres:postgres@127.0.0.1:5432/nobleblocks_new
Old database test query result: 1
New database test query result: 1
Starting migration process
Old database: 150 users, 500 posts
New database: 0 users, 0 posts
Starting user migration...
Found 150 users to migrate
Migrated 100 users so far...
Migrated 150 users so far...
User migration summary: 150 migrated, 0 errors
User migration completed
Starting post migration...
Found 500 posts to migrate
Migrated 100 posts so far...
Migrated 200 posts so far...
Migrated 300 posts so far...
Migrated 400 posts so far...
Migrated 500 posts so far...
Post migration summary: 500 migrated, 0 errors
Post migration completed
Migration completed successfully!
Final counts - Users: 150, Posts: 500
```

## Troubleshooting

### Common Issues

1. **Database Connection Errors**
   - Verify database URLs in `.env` file
   - Ensure databases are running and accessible
   - Check network connectivity

2. **Permission Errors**
   - Ensure database user has appropriate permissions
   - Check if user can read from old database and write to new database

3. **Schema Mismatch**
   - Verify that target database has the correct schema
   - Check if all required tables exist

### Debug Mode

Run with debug logging to get more detailed information:

```bash
RUST_LOG=debug cargo run
```

## License

This project is part of the NobleBlocks ecosystem.
