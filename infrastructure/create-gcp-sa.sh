#!/bin/bash
set -e

PROJECT_ID=$1
if [ -z "$PROJECT_ID" ]; then
  echo "Usage: $0 <your-gcp-project-id>"
  exit 1
fi

SA_NAME="proxyforge-provisioner"
SA_EMAIL="${SA_NAME}@${PROJECT_ID}.iam.gserviceaccount.com"
KEY_PATH="./secrets/gcp-sa-key.json"

echo "Creating Service Account '$SA_NAME' in project '$PROJECT_ID'..."

# Create Service Account if it doesn't exist
gcloud iam service-accounts describe "$SA_EMAIL" --project="$PROJECT_ID" >/dev/null 2>&1 || \
  gcloud iam service-accounts create "$SA_NAME" \
    --display-name="ProxyForge Provisioner" \
    --project="$PROJECT_ID"

echo "Binding IAM roles..."
# Bind roles required to manage Compute Engine instances
gcloud projects add-iam-policy-binding "$PROJECT_ID" \
  --member="serviceAccount:${SA_EMAIL}" \
  --role="roles/compute.admin" \
  --condition=None >/dev/null

gcloud projects add-iam-policy-binding "$PROJECT_ID" \
  --member="serviceAccount:${SA_EMAIL}" \
  --role="roles/iam.serviceAccountUser" \
  --condition=None >/dev/null

echo "Creating and downloading key file to '$KEY_PATH'..."
mkdir -p ./secrets
gcloud iam service-accounts keys create "$KEY_PATH" \
  --iam-account="$SA_EMAIL" \
  --project="$PROJECT_ID"

echo "✅ Service Account setup complete."
echo "Ensure you have enabled the 'Compute Engine API' in your GCP project."