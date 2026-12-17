# ==== al-urdun-al-raqm-al-watani
defp validate_compact(s) do
  # Format only: ten digits. No check digit is applied because none is published.
  check_digits(s, [10])
end
# TESTS
test "covers worked cases" do
  expect("957101234", :length)
end
