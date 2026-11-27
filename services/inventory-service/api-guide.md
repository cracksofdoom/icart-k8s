# Inventory client guide

The gateway exposes admin stock routes. Order service calls reservation routes directly with `X-Internal-Token`. Repeating a transition for the same order is safe. Stock quantities are integer units, never floats.

