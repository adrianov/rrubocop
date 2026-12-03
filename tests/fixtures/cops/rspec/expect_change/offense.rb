expect { run }.to change { Foo.bar }
                  ^^^^^^ RSpec/ExpectChange: Prefer `change(Foo, :bar)`.
