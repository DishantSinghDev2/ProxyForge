#!/bin/bash
set -e

VM_NAME=$1
VM_REGION=$2
VM_ZONE="${VM_REGION}-a" # Simple assumption for zone

if [ -z "$VM_NAME" ] || [ -z "$VM_REGION" ]; then
  echo "Usage: $0 <vm-name> <vm-region>"
  exit 1
fi

GCP_PROJECT_ID=$(gcloud config get-value project)
GCP_VM_IMAGE_FAMILY=${GCP_VM_IMAGE_FAMILY:-debian-12}
GCP_VM_IMAGE_PROJECT=${GCP_VM_IMAGE_PROJECT:-debian-cloud}
GCP_VM_MACHINE_TYPE=${GCP_VM_MACHINE_TYPE:-e2-micro}

echo "Creating instance '$VM_NAME' in zone '$VM_ZONE'..."

gcloud compute instances create "$VM_NAME" \
  --project="$GCP_PROJECT_ID" \
  --zone="$VM_ZONE" \
  --machine-type="$GCP_VM_MACHINE_TYPE" \
  --network-interface=network-tier=PREMIUM,stack-type=IPV4_ONLY \
  --maintenance-policy=MIGRATE \
  --provisioning-model=STANDARD \
  --instance-termination-action=DELETE \
  --scopes=https://www.googleapis.com/auth/devstorage.read_only,https://www.googleapis.com/auth/logging.write,https://www.googleapis.com/auth/monitoring.write,https://www.googleapis.com/auth/servicecontrol,https://www.googleapis.com/auth/service.management.readonly,https://www.googleapis.com/auth/trace.append \
  --create-disk=auto-delete=yes,boot=yes,device-name=instance-1,image-project="$GCP_VM_IMAGE_PROJECT",image-family="$GCP_VM_IMAGE_FAMILY",mode=rw,size=10,type=projects/"$GCP_PROJECT_ID"/zones/"$VM_ZONE"/diskTypes/pd-balanced \
  --no-shielded-secure-boot \
  --shielded-vtpm \
  --shielded-integrity-monitoring \
  --labels=proxyforge-managed=true \
  --metadata-from-file startup-script=./infrastructure/vm-startup.sh

echo "Instance '$VM_NAME' created."