while true
  [1, 2, 3].include?(e)
  ^^^^^^^^^ Performance/CollectionLiteralInLoop: Avoid immutable Array literals in loops. It is better to extract it into a local variable or a constant.
end

while i < 100
  { foo: :bar }.key?(:foo)
  ^^^^^^^^^^^^^ Performance/CollectionLiteralInLoop: Avoid immutable Hash literals in loops. It is better to extract it into a local variable or a constant.
end

until i < 100
  [1, 2, 3].include?(e)
  ^^^^^^^^^ Performance/CollectionLiteralInLoop: Avoid immutable Array literals in loops. It is better to extract it into a local variable or a constant.
end

until i < 100
  { foo: :bar }.key?(:foo)
  ^^^^^^^^^^^^^ Performance/CollectionLiteralInLoop: Avoid immutable Hash literals in loops. It is better to extract it into a local variable or a constant.
end

for i in 1..100
  [1, 2, 3].include?(e)
  ^^^^^^^^^ Performance/CollectionLiteralInLoop: Avoid immutable Array literals in loops. It is better to extract it into a local variable or a constant.
end

for i in 1..100
  { foo: :bar }.key?(:foo)
  ^^^^^^^^^^^^^ Performance/CollectionLiteralInLoop: Avoid immutable Hash literals in loops. It is better to extract it into a local variable or a constant.
end

begin
  [1, 2, 3].include?(e)
  ^^^^^^^^^ Performance/CollectionLiteralInLoop: Avoid immutable Array literals in loops. It is better to extract it into a local variable or a constant.
end while i < 100

begin
  { foo: :bar }.key?(:foo)
  ^^^^^^^^^^^^^ Performance/CollectionLiteralInLoop: Avoid immutable Hash literals in loops. It is better to extract it into a local variable or a constant.
end while i < 100

begin
  [1, 2, 3].include?(e)
  ^^^^^^^^^ Performance/CollectionLiteralInLoop: Avoid immutable Array literals in loops. It is better to extract it into a local variable or a constant.
end until i < 100

begin
  { foo: :bar }.key?(:foo)
  ^^^^^^^^^^^^^ Performance/CollectionLiteralInLoop: Avoid immutable Hash literals in loops. It is better to extract it into a local variable or a constant.
end until i < 100

loop do
  [1, 2, 3].include?(e)
  ^^^^^^^^^ Performance/CollectionLiteralInLoop: Avoid immutable Array literals in loops. It is better to extract it into a local variable or a constant.
end

loop do
  { foo: :bar }.key?(:foo)
  ^^^^^^^^^^^^^ Performance/CollectionLiteralInLoop: Avoid immutable Hash literals in loops. It is better to extract it into a local variable or a constant.
end

Kernel.loop do
  [1, 2, 3].index(e)
  ^^^^^^^^^ Performance/CollectionLiteralInLoop: Avoid immutable Array literals in loops. It is better to extract it into a local variable or a constant.
end

array.all? do |e|
  [1, 2, 3].include?(e)
  ^^^^^^^^^ Performance/CollectionLiteralInLoop: Avoid immutable Array literals in loops. It is better to extract it into a local variable or a constant.
end

array.all? do |e|
  { foo: :bar }.key?(:foo)
  ^^^^^^^^^^^^^ Performance/CollectionLiteralInLoop: Avoid immutable Hash literals in loops. It is better to extract it into a local variable or a constant.
end

all? do |e|
  [1, 2, 3].include?(e)
  ^^^^^^^^^ Performance/CollectionLiteralInLoop: Avoid immutable Array literals in loops. It is better to extract it into a local variable or a constant.
end

while true
  [1, 2, 3] == [1, 2, 3]
  ^^^^^^^^^ Performance/CollectionLiteralInLoop: Avoid immutable Array literals in loops. It is better to extract it into a local variable or a constant.
  [1, 2, 3] + [4]
  ^^^^^^^^^ Performance/CollectionLiteralInLoop: Avoid immutable Array literals in loops. It is better to extract it into a local variable or a constant.
  [1, 2, 3][0]
  ^^^^^^^^^ Performance/CollectionLiteralInLoop: Avoid immutable Array literals in loops. It is better to extract it into a local variable or a constant.
  { foo: :bar }[:foo]
  ^^^^^^^^^^^^^ Performance/CollectionLiteralInLoop: Avoid immutable Hash literals in loops. It is better to extract it into a local variable or a constant.
  %i[admin superadmin].include?(:admin)
  ^^^^^^^^^^^^^^^^^^^^ Performance/CollectionLiteralInLoop: Avoid immutable Array literals in loops. It is better to extract it into a local variable or a constant.
end

{
  voucher: { factory: :voucher, title: 'ваучер' },
  gift_card: { factory: :gift_card, title: 'подарочная карта' }
}.each do |kind, config|
  {
  ^ Performance/CollectionLiteralInLoop: Avoid immutable Hash literals in loops. It is better to extract it into a local variable or a constant.
    cancelled: 'отменён',
    expired: 'истёк',
    declined: 'отклонён',
    failed_by_us: 'не был создан'
  }.each do |status, status_name|
    puts status
  end
end
