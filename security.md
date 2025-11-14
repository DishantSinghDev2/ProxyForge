# ProxyForge Security

This document outlines the security model, potential threats, and mitigation strategies for the ProxyForge platform.

### Guiding Principles

*   **Least Privilege:** All components (users, service accounts, applications) should only have the minimum permissions required to function.
*   **Defense in Depth:** Security is applied in layers, from the network edge to the application code.
*   **Secure Defaults:** The default configuration should be the most secure configuration.
*   **Never Trust User Input:** All data coming from external sources must be validated and sanitized.

### Threat Model

1.  **Unauthorized API Access & Resource Hijacking:**
    *   **Threat:** An attacker gains access to a user's API key or JWT, allowing them to provision/delete resources, leading to financial loss for the user or platform owner.
    *   **Mitigation:**
        *   **Authentication:** All sensitive endpoints are protected by JWT Bearer tokens with short expiry times.
        *   **API Keys:** API keys are stored as hashes in the database.
        *   **Rate Limiting:** Per-IP and per-key rate limits are enforced via Redis to slow down brute-force attacks.
        *   **Quotas:** Hard limits on the number of active VMs per user prevent resource exhaustion attacks.

2.  **VM-level Exploits and Abuse:**
    *   **Threat:** A user leverages their provisioned proxy/VPN VM for malicious activities (DDoS, spam, C&C). A vulnerability in the proxy software could lead to VM takeover.
    *   **Mitigation:**
        *   **Minimalist VM Image:** VMs are built from a minimal Debian 12 base image to reduce the attack surface.
        *   **Firewall:** `iptables` rules on each VM restrict access to only the necessary ports (SSH, proxy service). All other inbound traffic is dropped.
        *   **Monitoring:** The `vm-agent` reports bandwidth usage. Heuristics can be built to detect anomalous traffic patterns.
        *   **Abuse Throttling:** The API can implement logic to temporarily ban users exhibiting high churn (create/delete cycles).

3.  **Infrastructure Compromise:**
    *   **Threat:** The GCP Service Account key is leaked, granting the attacker control over all managed VMs in the project.
    *   **Mitigation:**
        *   **Least Privilege IAM:** The service account is granted only `Compute Admin` and `Service Account User` roles, scoped to the project. It cannot access other GCP services like storage buckets or databases.
        *   **Secrets Management:** Keys are managed via `.env` files (which should be git-ignored) and mounted into containers at runtime. For production, these should be migrated to a dedicated secrets manager like GCP Secret Manager or HashiCorp Vault.

4.  **Billing and Financial Abuse:**
    *   **Threat:** A bug or coordinated attack leads to mass-provisioning of VMs, causing runaway GCP costs.
    *   **Mitigation:**
        *   **GCP Billing Alerts:** The README *mandates* setting up billing alerts and budget actions in GCP as the primary safety net.
        *   **Global Hard Limit:** The `GLOBAL_MAX_VMS` environment variable provides a software-level failsafe in the provisioner to stop creating new VMs.
        *   **Account Balance Model:** Users cannot provision resources without a positive account balance, preventing unpaid-for usage.