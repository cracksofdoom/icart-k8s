# Kubernetes operations

All Make targets pass `K8S_CONTEXT` explicitly. The default is `kind-icart`; `K8S_ENV=dev` selects namespace `icart` and `K8S_ENV=prod` selects `icart-prod`. Override `K8S_NAMESPACE` if needed. Check the target before a write with `make k8s-context` and inspect manifests with `make k8s-validate` or `make k8s-diff`.

## Local kind cluster

```sh
make setup
make k8s-dev-up
make k8s-secret-apply
make images
make k8s-load-images
make k8s-apply
make k8s-status
make k8s-smoke
```

`k8s-dev-up` needs `kind` and installs Metrics Server for HPA CPU readings; `k8s-metrics-up` can repair an existing cluster. The dev Metrics Server uses `--kubelet-insecure-tls` for kind's self-signed kubelet certificate; this setting is limited to the local test cluster. `k8s-apply` checks for the secret, reapplies migration Jobs, creates the dev Kafka topics, waits for migrations and deployment rollouts. Migration scripts must remain idempotent. It does not create the secret automatically. To remove the local cluster, run `make k8s-dev-down`.

## Daily commands

| Operation | Command |
| --- | --- |
| Check target context and namespace | `make k8s-context` |
| Cluster details | `make k8s-cluster-info` |
| Render manifests offline | `make k8s-validate K8S_ENV=prod` |
| Preview changes | `make k8s-diff K8S_ENV=prod K8S_CONTEXT=<context>` |
| Deploy | `make k8s-apply K8S_ENV=prod K8S_CONTEXT=<context>` |
| Workload status | `make k8s-status` |
| Pods, Services, Jobs, HPAs, PDBs, events | `make k8s-pods`, `make k8s-services`, `make k8s-jobs`, `make k8s-hpa`, `make k8s-pdb`, `make k8s-events` |
| Service logs | `make k8s-logs K8S_SERVICE=order-service` |
| Migration logs | `make k8s-job-logs K8S_SERVICE=order` |
| Describe a service | `make k8s-describe K8S_SERVICE=order-service` |
| Wait for rollout | `make k8s-rollout K8S_SERVICE=order-service` |
| Restart | `make k8s-restart K8S_SERVICE=order-service` |
| Undo last rollout | `make k8s-undo K8S_SERVICE=order-service` |
| Scale | `make k8s-scale K8S_SERVICE=order-service K8S_REPLICAS=3` |
| Port forward | `make k8s-port-forward K8S_SERVICE=api-gateway LOCAL_PORT=3000 REMOTE_PORT=3000` |
| Pod resource usage | `make k8s-top` |
| Checkout smoke test | `make k8s-smoke` |
| Remove overlay | `make k8s-delete` |

`k8s-secret-apply` loads the local `.env` file into the namespace's `icart-service-secrets`. Supply production secrets through your normal secret manager instead. The prod overlay references a placeholder image registry and expects PostgreSQL, Redis, and Kafka to be provided as managed services with DNS aliases `postgres`, `redis`, and `kafka` in the namespace. Configure these dependencies and the Ingress host before production use. The manifests include service accounts without API permissions, ConfigMap and Secret references, network policies, probes, resource limits, HPA, PDB, and migration Jobs.

The dev overlay was applied to the local `kind-icart` cluster and passed `make k8s-smoke`. The production overlay has not been applied to a live cluster.
