# Small text and number utilities used by a log-processing tool.
module Compute
  CRC_TABLE = (0...256).map do |i|
    c = i
    8.times { c = (c & 1) == 1 ? (0xEDB88320 ^ (c >> 1)) : (c >> 1) }
    c
  end.freeze

  module_function

  def levenshtein(a, b)
    return 0 if a == b
    a = a.chars
    b = b.chars
    return b.length if a.empty?
    return a.length if b.empty?
    prev = (0..b.length).to_a
    a.each_with_index do |ca, i|
      cur = [i + 1]
      b.each_with_index do |cb, j|
        cost = ca == cb ? 0 : 1
        cur << [prev[j + 1] + 1, cur[j] + 1, prev[j] + cost].min
      end
      prev = cur
    end
    prev.last
  end

  def crc32(text)
    crc = 0xFFFFFFFF
    text.each_byte { |byte| crc = CRC_TABLE[(crc ^ byte) & 0xFF] ^ (crc >> 8) }
    crc ^ 0xFFFFFFFF
  end

  def top_words(text, k)
    raise ArgumentError, "k must not be negative" if k.negative?
    counts = Hash.new(0)
    text.downcase.split(/[^[:alnum:]']+/).each do |raw|
      w = raw.gsub(/\A'+|'+\z/, "")
      counts[w] += 1 unless w.empty?
    end
    counts.sort_by { |w, n| [-n, w] }.first(k).map { |w, n| [w, n] }
  end

  def roman(n)
    raise ArgumentError, "out of range" unless (1..3999).cover?(n)
    table = [[1000, "M"], [900, "CM"], [500, "D"], [400, "CD"], [100, "C"], [90, "XC"],
             [50, "L"], [40, "XL"], [10, "X"], [9, "IX"], [5, "V"], [4, "IV"], [1, "I"]]
    out = +""
    table.each do |value, sym|
      while n >= value
        out << sym
        n -= value
      end
    end
    out
  end
end
