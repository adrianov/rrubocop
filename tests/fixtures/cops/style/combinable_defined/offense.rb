defined?(Foo) && defined?(Foo::Bar)
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Style/CombinableDefined: Combine nested `defined?` calls.
defined?(foo) && defined?(foo.bar) && defined?(foo.bar.baz)
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Style/CombinableDefined: Combine nested `defined?` calls.
