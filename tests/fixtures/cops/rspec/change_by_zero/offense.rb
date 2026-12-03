expect { run }.to change(Foo, :bar).by(0)
                  ^^^^^^^^^^ RSpec/ChangeByZero: Prefer `not_to change` over `to change.by(0)`.
