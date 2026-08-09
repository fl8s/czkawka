# Real Data Testing with Git LFS and Encryption

When developing or testing the application, it is often useful to test against real-world data without exposing sensitive information in the public repository. This guide explains how to use Git LFS and encryption to safely store and share a dataset (such as a SQLite database and a directory of images) for development purposes.

By following this approach, the encrypted data blob is stored in Git LFS, meaning it won't bloat the repository for users who don't need it. Developers who want to test against the real data will need the decryption key to access the raw data.

## 1. Configure Git LFS

First, ensure Git LFS is installed and initialized in your repository:

```bash
git lfs install
```

Next, configure Git LFS to track the encrypted files. We will use the `.enc` extension for our encrypted data blob:

```bash
git lfs track "*.enc"
```

This will create or update a `.gitattributes` file. Commit this file to the repository:

```bash
git add .gitattributes
git commit -m "Track encrypted data files with Git LFS"
```

## 2. Ignore Raw Data

To prevent accidentally committing the unencrypted raw data, add the raw file and directory names to your `.gitignore`. For example, if your dataset consists of a `database.sqlite` file and an `images/` directory:

```bash
echo "database.sqlite" >> .gitignore
echo "images/" >> .gitignore
echo "real_data.tar.gz" >> .gitignore
git add .gitignore
git commit -m "Ignore raw data files"
```

## 3. Scripts for Encryption and Decryption

Below are example scripts to pack your SQLite database and images directory into a tarball, encrypt it for safe storage in Git LFS, and then decrypt and unpack it when needed.

### Encrypt Data (`encrypt_real_data.sh`)

This script creates a tarball of the data and then encrypts it using `openssl`.

```bash
#!/bin/bash
# encrypt_real_data.sh

# Stop on any error
set -e

echo "Packing data..."
# Create a tarball containing the sqlite DB and images directory
tar -czf real_data.tar.gz database.sqlite images/

echo "Encrypting data..."
# Encrypt the tarball using AES-256-CBC
# It will prompt you to enter and verify a password
openssl enc -aes-256-cbc -salt -in real_data.tar.gz -out real_data.tar.gz.enc

echo "Cleaning up unencrypted tarball..."
rm real_data.tar.gz

echo "Done! You can now commit 'real_data.tar.gz.enc' to the repository using Git LFS."
```

### Decrypt Data (`decrypt_real_data.sh`)

This script decrypts the LFS blob and unpacks it so you can test against the real data.

```bash
#!/bin/bash
# decrypt_real_data.sh

# Stop on any error
set -e

if [ ! -f "real_data.tar.gz.enc" ]; then
    echo "Error: Encrypted data blob not found!"
    return 1
fi

echo "Decrypting data..."
# Decrypt the tarball using AES-256-CBC
# It will prompt you to enter the password
openssl enc -aes-256-cbc -d -in real_data.tar.gz.enc -out real_data.tar.gz

echo "Unpacking data..."
tar -xzf real_data.tar.gz

echo "Cleaning up decrypted tarball..."
rm real_data.tar.gz

echo "Done! The real data has been unpacked and is ready for use."
```

## 4. Usage Workflow

1. **Adding Data:** Place your `database.sqlite` and `images/` in the required location, run `./encrypt_real_data.sh`, provide a password, and then commit and push `real_data.tar.gz.enc`. Share the password securely with developers who need access.
2. **Developing:** A developer clones the repository (with Git LFS enabled), runs `./decrypt_real_data.sh`, provides the password, and uses the raw data for testing.
