Rails.application.routes.draw do
  match 'photos/:id', to: 'photos#show', via: :get
  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/MatchRoute: Use `get` instead of `match` to define a route.
  match ':controller/:action/:id'
  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/MatchRoute: Use `get` instead of `match` to define a route.
  match 'a' => 'b', via: :get
  ^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/MatchRoute: Use `get` instead of `match` to define a route.
  match 'photos', to: 'p#s', via: :put
  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/MatchRoute: Use `put` instead of `match` to define a route.
  match 'photos/:id', to: 'photos#show', via: :get if Rails.env.development?
  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/MatchRoute: Use `get` instead of `match` to define a route.
end
