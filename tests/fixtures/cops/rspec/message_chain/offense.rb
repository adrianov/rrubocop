allow(foo).to receive_message_chain(:bar, :baz).and_return(42)
              ^^^^^^^^^^^^^^^^^^^^^ RSpec/MessageChain: Avoid stubbing using `receive_message_chain`.