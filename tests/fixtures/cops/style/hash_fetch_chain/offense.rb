hash.fetch('foo', nil).fetch('bar', nil)
     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Style/HashFetchChain: Use `dig('foo', 'bar')` instead.
hash.fetch('foo', {}).fetch('bar', nil)
     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Style/HashFetchChain: Use `dig('foo', 'bar')` instead.
hash.fetch('foo', nil)&.fetch('bar', nil)
     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Style/HashFetchChain: Use `dig('foo', 'bar')` instead.
hash.fetch('foo', Hash.new).fetch('bar', nil)
     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Style/HashFetchChain: Use `dig('foo', 'bar')` instead.
hash.fetch('a', nil).fetch('b', nil).fetch('c', nil)
     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Style/HashFetchChain: Use `dig('a', 'b', 'c')` instead.
