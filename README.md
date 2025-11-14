# ProxyForge 🚀

**A production-grade, multi-tenant VPN & Proxy provisioning API built with Rust, designed for speed, security, and resellers.**

---

### ⚠️ Important Safety Note: Manage Your Cloud Costs!

This project creates and manages real cloud infrastructure on Google Cloud Platform (GCP), which costs money. Unchecked, this can lead to significant and unexpected bills.

**You MUST configure billing alerts to prevent runaway costs.**

1.  **Go to the GCP Billing Console:** [https://console.cloud.google.com/billing](https://console.cloud.google.com/billing)
2.  Select your billing account and go to the **Budgets & alerts** section.
3.  **Create a Budget:**
    *   Give it a name (e.g., "ProxyForge-Safety-Limit").
    *   Apply it to your `proxyforge` project.
    *   Set a monthly budget amount you are comfortable with (e.g., $50).
    *   **Under "Actions", set threshold alerts.** Set an alert at 50%, 90%, and 100% of your budget to notify you by email.
    *   **Crucially, for the 100% threshold, you can trigger a Pub/Sub topic to programmatically disable billing for the project, shutting down all resources.** This is your strongest safety net.

**Additionally, set the `GLOBAL_MAX_VMS` and `GCP_BILLING_ALERT_THRESHOLD` variables in your `.env` file as a software-level safeguard.**

---

### Features

*   **High-Performance API:** Built with Rust (Axum + Tokio) for maximum speed and low latency.
*   **Multi-Tenant & Reseller Ready:** Manage users, quotas, and API keys.
*   **Automated Provisioning:** Creates GCP Compute Engine instances on demand.
*   **Multiple Proxy Types:** Supports SOCKS5, HTTP, and WireGuard (via vm-agent).
*   **Secure by Design:** JWT authentication, rate-limiting, hashed secrets, and strict firewall rules.
*   **Cloudflare Tunnel Integration:** Expose your API securely without opening firewall ports.
*   **Production Ready:** Full Docker Compose setup, CI/CD workflow, and monitoring stubs.
*   **Bandwidth Metering:** `vm-agent` reports usage metrics back to the central API.

### High-Level Architecture

![Architecture Diagram](https://your-image-host.com/proxyforge-arch.png) <!-- It's highly recommended to create and link to a diagram -->

*   **`api` (Rust):** The main public-facing JSON API.
*   **`provisioner-worker` (Rust):** A background worker that processes VM creation/deletion jobs from a Redis queue.
*   **`vm-agent` (Rust):** A lightweight daemon on each provisioned VM that manages proxy services and reports metrics.
*   **`db` (MongoDB):** The primary data store for users, proxies, quotas, etc.
*   **`cache` (Redis):** Used as a job queue and for rate-limiting.
*   **`cloudflared`:** A container that creates a secure tunnel from Cloudflare's edge to your `api` service.

### Quickstart (Local Development)

#### Prerequisites

*   Docker & Docker Compose
*   A Google Cloud Platform (GCP) project with billing enabled.
*   `gcloud` CLI installed and authenticated (`gcloud auth login`, `gcloud auth application-default login`).
*   A Cloudflare account.

#### 1. Clone & Configure

```bash
git clone https://github.com/your-username/proxyforge.git
cd proxyforge

# Create your environment file
cp .env.example .env