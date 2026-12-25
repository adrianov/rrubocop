# frozen_string_literal: true

list.select { |item| item.matches_regexp?(/regexp/) }
list.select { |item| item.foo =~ /regexp/ }
list.select { |item, index| item =~ /regexp/ }
list.select do |item|
  item =~ /regexp/
  item.valid?
end
ENV.select { |key, _| key =~ /regexp/ }
Hash.new.select { |key, _| key =~ /regexp/ }
{ a: 1 }.select { |key, _| key =~ /regexp/ }
params.to_h.select { |key, _| key =~ /regexp/ }
CONFIG_HASH.select { |key, _| key =~ /regexp/ }
list.select { |item| item.include?('substring') }
