---
description: Debug CDA variant detection failures — why the CDA isn't selecting the right variant, or why a variant-specific service is returning base-variant data. Usage — /variant-debug [expected_variant_name]
---

The user wants to debug variant detection. The optional argument is the variant they
expect to be active (e.g., `BMS453_Variant_005000`).

Work through these steps in order.

---

## Step 1: Check what variant the simulator is actually running

Run: `curl -s http://localhost:8080/variant | jq .`

This returns something like:
```json
{"name": "BMS453_Variant_005000", "is_base": false, "is_active": true}
```

If the simulator is showing the wrong variant (or the base when you expected a specific one),
note this — the simulator may have been started without `-v`.

---

## Step 2: Check what override patterns are applied

Run: `curl -s http://localhost:8080/overrides | jq .`

Variant detection works by **overriding the identification service's response parameters**
with values that match the variant's detection pattern. These overrides appear here.

If the list is **empty** for a non-base variant, this is the key problem:
> The simulator found no variant detection patterns in the MDD for this variant.
> The log message `"No variant detection patterns found - CDA may not detect this variant correctly"`
> would have been emitted at startup (silently scrolled past).
> **Solution:** Restart the simulator — `apply_variant_patterns()` only runs at startup.

If overrides exist, note which parameters are set and their values (these are the
identification bytes that tell CDA which variant is running).

---

## Step 3: Compare services across variants

Run:
```bash
cargo run --example compare_variant_services -- mdds/BMS453_00.04.02.mdd 2>&1 | head -100
```

This shows which services differ between base and each non-base variant. Use this to:
- Confirm the expected variant actually has different services
- Identify which service carries the variant identification data
- See which parameters are variant-specific

---

## Step 4: Explain the detection lifecycle

Summarise the correct startup order and what to do when it goes wrong:

**Normal flow:**
1. Simulator starts with `-v BMS453_Variant_XXXXXX`
2. `apply_variant_patterns()` overrides the identification service's response
3. CDA starts and probes the ECU
4. CDA reads the identification service response and matches it against MDD patterns
5. CDA selects the correct variant

**Common failure modes:**

| Symptom | Cause | Fix |
|---------|-------|-----|
| CDA always uses base variant | Simulator has no patterns for this variant | Restart simulator; check MDD for this variant |
| Simulator shows correct variant but CDA shows base | CDA was started before simulator had patterns applied | Restart CDA after simulator is fully ready |
| `curl /variant` shows wrong variant | Simulator was started without `-v` flag | Restart simulator with correct `-v` flag |
| Variant-specific service not available | CDA detected wrong variant at startup | Restart both in correct order: sim first, then CDA |

---

## Step 5: Check the identification service response

Find the identification service name (typically `Identification_RenaultR2` or similar):

```bash
curl -s http://localhost:8080/services | jq '.[].name' | grep -i ident
```

Then inspect what the simulator is currently returning for it:
```bash
curl -s http://localhost:8080/services/Identification_RenaultR2 | jq .
```

The `response_params` with overrides applied should contain the variant-identifying bytes.

---

## Step 6: Summary

Report:
- What variant the simulator thinks it's running
- Whether detection patterns were applied (overrides list)
- Whether the CDA would have detected the correct variant
- Recommended restart sequence if needed
