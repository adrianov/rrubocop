ALL_SEPARATORS = /\A#{SEPARATORS}\Z/
pattern.scan(TOKEN).reject { |token| token.match?(ALL_SEPARATORS) }

pattern.scan(TOKEN).reject { |token| token.match?(/\A#{SEPARATORS}\Z/o) }

@separators ||= /\A#{SEPARATORS}\Z/

token.match?(/\A#{dynamic}\Z/)

token.match?(/#{SEPARATORS}/)

token.match?(%r{\A#{SEPARATORS}\Z}o)

token.match?(%r{foo#{SEPARATORS}}o)
