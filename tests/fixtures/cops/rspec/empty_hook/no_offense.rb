before { create_users }
after do
  cleanup_users
end