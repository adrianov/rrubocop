before { allow_any_instance_of(MyClass).to receive(:foo) }
         ^^^^^^^^^^^^^^^^^^^^^^^ RSpec/AnyInstance: Avoid stubbing using `allow_any_instance_of`.