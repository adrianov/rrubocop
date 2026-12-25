Record.transaction do
  raise 'nope' if user.active?
  next if user.inactive?
  items.each do |item|
    break if item.bad?
  end
end
CustomModel.custom_transaction do
  return if user.active?
end
