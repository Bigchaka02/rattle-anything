import { test } from "node:test";
import assert from "node:assert/strict";
import { PLANS } from "../../lib/pro.ts";
import { catalog } from "./commerce.mjs";
const { profile, search } = catalog(PLANS);
test("only public Pro subscriptions can be purchased", () => {
  assert.deepEqual(Object.keys(profile.ucp.capabilities), [
    "dev.ucp.shopping.catalog.search",
  ]);
  assert.deepEqual(profile.ucp.payment_handlers, {});
  assert.equal(PLANS.free.price, 0);
  for (const plan of [PLANS.team, PLANS.enterprise, PLANS.free])
    assert.equal(plan.checkout, undefined);
  for (const plan of [PLANS.pro.monthly, PLANS.pro.yearly])
    assert.match(
      plan.checkout,
      /^https:\/\/buy\.polar\.sh\/polar_cl_[A-Za-z0-9]+$/,
    );
  assert.equal(PLANS.pro.yearly.promotion, undefined);
  assert.deepEqual(
    search({}).products[0].variants.map((v) => v.price.amount),
    [1900, 19000],
  );
});
test("search filters and malformed requests", () => {
  assert.equal(
    search({ query: "Pro annual" }).products[0].variants[0].id,
    "pro-yearly",
  );
  assert.equal(
    search({ filters: { price: { max: 1900 } } }).products[0].variants.length,
    1,
  );
  assert.deepEqual(search({ query: "team" }).products, []);
  for (const arg of [
    null,
    [],
    { query: 3 },
    { filters: { price: { min: -1 } } },
    { pagination: { limit: 0 } },
  ])
    assert.throws(() => search(arg));
});
