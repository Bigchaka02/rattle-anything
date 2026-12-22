// Serialized into the edge worker. No credentials, buyer state or payment calls.
export function catalog(plans) {
  const version = "2026-08-25";
  const base = "https://ucp.dev/" + version;
  const origin = new URL(plans.url).origin;
  const capability = "dev.ucp.shopping.catalog.search";
  const profile = {
    ucp: {
      version,
      services: {
        "dev.ucp.shopping": [
          {
            version,
            transport: "rest",
            endpoint: origin + "/ucp",
            spec: base + "/specification/overview",
            schema: base + "/services/shopping/rest.openapi.json",
          },
        ],
      },
      capabilities: {
        [capability]: [
          {
            version,
            spec: base + "/specification/shopping/catalog/search",
            schema: base + "/schemas/shopping/catalog_search.json",
          },
        ],
      },
      payment_handlers: {},
    },
  };
  function search(input) {
    const object = (x) =>
      x !== null && typeof x === "object" && !Array.isArray(x);
    if (!object(input)) throw Error("Invalid request");
    const { query = "", filters = {}, pagination = {} } = input;
    if (
      typeof query !== "string" ||
      !object(filters) ||
      !object(pagination) ||
      (pagination.limit !== undefined &&
        (!Number.isSafeInteger(pagination.limit) || pagination.limit < 1)) ||
      pagination.cursor !== undefined
    )
      throw Error("Invalid search");
    const { price = {}, categories = [] } = filters;
    if (
      !object(price) ||
      !Array.isArray(categories) ||
      categories.some((x) => typeof x !== "string")
    )
      throw Error("Invalid filters");
    const { min = 0, max = Number.MAX_SAFE_INTEGER } = price;
    if (![min, max].every(Number.isSafeInteger) || min < 0 || min > max)
      throw Error("Invalid price range");
    const pro = plans.pro;
    const terms = query.trim().toLowerCase().split(/\s+/);
    const variants = ["monthly", "yearly"]
      .filter((period) => {
        const amount = pro[period].price * 100;
        const keywords = [
          pro.name,
          period,
          "subscription developer software migration skills local security checks",
          period === "yearly" ? "annual" : "",
        ]
          .join(" ")
          .toLowerCase();
        return (
          amount >= min &&
          amount <= max &&
          terms.every((term) => keywords.includes(term))
        );
      })
      .map((period) => ({
        id: "pro-" + period,
        title: pro.name + " " + period,
        description: {
          plain:
            "USD per " +
            (period === "monthly" ? "month" : "year") +
            ". " +
            pro.terms,
        },
        price: { currency: plans.currency, amount: pro[period].price * 100 },
        url: plans.url + "#plan-pro",
      }));
    // Only the self-service product has purchasable variants. No cart or checkout API.
    const products =
      variants.length && !categories.length
        ? [
            {
              id: "rust-anything-pro",
              title: pro.name,
              url: plans.url,
              description: {
                plain:
                  "Migration skills and local security checks. Standard recurring prices. Eligible monthly subscriptions may receive a launch discount on Polar.",
              },
              price_range: {
                min: variants[0].price,
                max: variants.at(-1).price,
              },
              variants,
            },
          ]
        : [];
    return {
      ucp: {
        version,
        status: "success",
        capabilities: { [capability]: [{ version }] },
      },
      products,
    };
  }
  return { profile, search };
}
