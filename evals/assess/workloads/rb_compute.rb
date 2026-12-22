require_relative "lib/compute"

rng = Random.new(7)
alpha = "abcdefghijklmnopqrstuvwxyz é'".chars
words = %w[error warn info disk full retry user's timeout Ok ok net db]
word = ->(n) { Array.new(n) { alpha[rng.rand(alpha.length)] }.join }
pool = Array.new(400) do
  [word.(rng.rand(25)), word.(rng.rand(25)), word.(rng.rand(201)),
   Array.new(rng.rand(61)) { words[rng.rand(words.length)] }.join(" "), rng.rand(7), rng.rand(1..3999)]
end
8.times do
  pool.each do |a, b, blob, text, k, n|
    Compute.levenshtein(a, b)
    Compute.crc32(blob)
    Compute.top_words(text, k)
    Compute.roman(n)
  end
end
