use super::*;
#[path = "flat_numeric/conversion_a.rs"]
mod conversion_a;
#[path = "flat_numeric/conversion_b.rs"]
mod conversion_b;
#[path = "flat_numeric/validation.rs"]
mod validation;

source_test!(
    every_flat_number_has_exactly_one_model_rule,
    "tests/test_flat_numeric_policy.py::test_every_flat_number_has_exactly_one_model_rule",
    { validation::every_flat_number_has_exactly_one_model_rule() }
);
source_test!(
    a_fractional_count_is_refused_before_conversion_case_001,
    "tests/test_flat_numeric_policy.py::test_a_fractional_count_is_refused_before_conversion[1.5-cores]",
    { validation::a_fractional_count_is_refused_before_conversion_case_001() }
);
source_test!(
    a_fractional_count_is_refused_before_conversion_case_002,
    "tests/test_flat_numeric_policy.py::test_a_fractional_count_is_refused_before_conversion[1.5-mediaVideo]",
    { validation::a_fractional_count_is_refused_before_conversion_case_002() }
);
source_test!(
    a_fractional_count_is_refused_before_conversion_case_003,
    "tests/test_flat_numeric_policy.py::test_a_fractional_count_is_refused_before_conversion[1.5-mediaAudio]",
    { validation::a_fractional_count_is_refused_before_conversion_case_003() }
);
source_test!(
    a_fractional_count_is_refused_before_conversion_case_004,
    "tests/test_flat_numeric_policy.py::test_a_fractional_count_is_refused_before_conversion[1.5-mediaSpeakers]",
    { validation::a_fractional_count_is_refused_before_conversion_case_004() }
);
source_test!(
    a_fractional_count_is_refused_before_conversion_case_005,
    "tests/test_flat_numeric_policy.py::test_a_fractional_count_is_refused_before_conversion[1.5-maxTouchPoints]",
    { validation::a_fractional_count_is_refused_before_conversion_case_005() }
);
source_test!(
    a_fractional_count_is_refused_before_conversion_case_006,
    "tests/test_flat_numeric_policy.py::test_a_fractional_count_is_refused_before_conversion[1.5-seed]",
    { validation::a_fractional_count_is_refused_before_conversion_case_006() }
);
source_test!(
    a_fractional_count_is_refused_before_conversion_case_007,
    "tests/test_flat_numeric_policy.py::test_a_fractional_count_is_refused_before_conversion[2.25-cores]",
    { validation::a_fractional_count_is_refused_before_conversion_case_007() }
);
source_test!(
    a_fractional_count_is_refused_before_conversion_case_008,
    "tests/test_flat_numeric_policy.py::test_a_fractional_count_is_refused_before_conversion[2.25-mediaVideo]",
    { validation::a_fractional_count_is_refused_before_conversion_case_008() }
);
source_test!(
    a_fractional_count_is_refused_before_conversion_case_009,
    "tests/test_flat_numeric_policy.py::test_a_fractional_count_is_refused_before_conversion[2.25-mediaAudio]",
    { validation::a_fractional_count_is_refused_before_conversion_case_009() }
);
source_test!(
    a_fractional_count_is_refused_before_conversion_case_010,
    "tests/test_flat_numeric_policy.py::test_a_fractional_count_is_refused_before_conversion[2.25-mediaSpeakers]",
    { validation::a_fractional_count_is_refused_before_conversion_case_010() }
);
source_test!(
    a_fractional_count_is_refused_before_conversion_case_011,
    "tests/test_flat_numeric_policy.py::test_a_fractional_count_is_refused_before_conversion[2.25-maxTouchPoints]",
    { validation::a_fractional_count_is_refused_before_conversion_case_011() }
);
source_test!(
    a_fractional_count_is_refused_before_conversion_case_012,
    "tests/test_flat_numeric_policy.py::test_a_fractional_count_is_refused_before_conversion[2.25-seed]",
    { validation::a_fractional_count_is_refused_before_conversion_case_012() }
);
source_test!(
    memory_refuses_a_fraction_no_device_reports,
    "tests/test_flat_numeric_policy.py::test_memory_refuses_a_fraction_no_device_reports",
    { validation::memory_refuses_a_fraction_no_device_reports() }
);
source_test!(
    legal_values_still_pass_and_survive_conversion_case_014,
    "tests/test_flat_numeric_policy.py::test_legal_values_still_pass_and_survive_conversion[fields0]",
    { validation::legal_values_still_pass_and_survive_conversion_case_014() }
);
source_test!(
    legal_values_still_pass_and_survive_conversion_case_015,
    "tests/test_flat_numeric_policy.py::test_legal_values_still_pass_and_survive_conversion[fields1]",
    { validation::legal_values_still_pass_and_survive_conversion_case_015() }
);
source_test!(
    legal_values_still_pass_and_survive_conversion_case_016,
    "tests/test_flat_numeric_policy.py::test_legal_values_still_pass_and_survive_conversion[fields2]",
    { validation::legal_values_still_pass_and_survive_conversion_case_016() }
);
source_test!(
    legal_values_still_pass_and_survive_conversion_case_017,
    "tests/test_flat_numeric_policy.py::test_legal_values_still_pass_and_survive_conversion[fields3]",
    { validation::legal_values_still_pass_and_survive_conversion_case_017() }
);
source_test!(
    legal_values_still_pass_and_survive_conversion_case_018,
    "tests/test_flat_numeric_policy.py::test_legal_values_still_pass_and_survive_conversion[fields4]",
    { validation::legal_values_still_pass_and_survive_conversion_case_018() }
);
source_test!(
    legal_values_still_pass_and_survive_conversion_case_019,
    "tests/test_flat_numeric_policy.py::test_legal_values_still_pass_and_survive_conversion[fields5]",
    { validation::legal_values_still_pass_and_survive_conversion_case_019() }
);
source_test!(
    legal_values_still_pass_and_survive_conversion_case_020,
    "tests/test_flat_numeric_policy.py::test_legal_values_still_pass_and_survive_conversion[fields6]",
    { validation::legal_values_still_pass_and_survive_conversion_case_020() }
);
source_test!(
    legal_values_still_pass_and_survive_conversion_case_021,
    "tests/test_flat_numeric_policy.py::test_legal_values_still_pass_and_survive_conversion[fields7]",
    { validation::legal_values_still_pass_and_survive_conversion_case_021() }
);
source_test!(
    legal_values_still_pass_and_survive_conversion_case_022,
    "tests/test_flat_numeric_policy.py::test_legal_values_still_pass_and_survive_conversion[fields8]",
    { validation::legal_values_still_pass_and_survive_conversion_case_022() }
);
source_test!(
    legal_values_still_pass_and_survive_conversion_case_023,
    "tests/test_flat_numeric_policy.py::test_legal_values_still_pass_and_survive_conversion[fields9]",
    { validation::legal_values_still_pass_and_survive_conversion_case_023() }
);
source_test!(
    legal_values_still_pass_and_survive_conversion_case_024,
    "tests/test_flat_numeric_policy.py::test_legal_values_still_pass_and_survive_conversion[fields10]",
    { validation::legal_values_still_pass_and_survive_conversion_case_024() }
);
source_test!(
    non_numbers_and_out_of_range_stay_refused_case_025,
    "tests/test_flat_numeric_policy.py::test_non_numbers_and_out_of_range_stay_refused[True]",
    { validation::non_numbers_and_out_of_range_stay_refused_case_025() }
);
source_test!(
    non_numbers_and_out_of_range_stay_refused_case_026,
    "tests/test_flat_numeric_policy.py::test_non_numbers_and_out_of_range_stay_refused[8]",
    { validation::non_numbers_and_out_of_range_stay_refused_case_026() }
);
source_test!(
    non_numbers_and_out_of_range_stay_refused_case_027,
    "tests/test_flat_numeric_policy.py::test_non_numbers_and_out_of_range_stay_refused[inf]",
    { validation::non_numbers_and_out_of_range_stay_refused_case_027() }
);
source_test!(
    non_numbers_and_out_of_range_stay_refused_case_028,
    "tests/test_flat_numeric_policy.py::test_non_numbers_and_out_of_range_stay_refused[nan]",
    { validation::non_numbers_and_out_of_range_stay_refused_case_028() }
);
source_test!(
    non_numbers_and_out_of_range_stay_refused_case_029,
    "tests/test_flat_numeric_policy.py::test_non_numbers_and_out_of_range_stay_refused[-1]",
    { validation::non_numbers_and_out_of_range_stay_refused_case_029() }
);
source_test!(
    non_numbers_and_out_of_range_stay_refused_case_030,
    "tests/test_flat_numeric_policy.py::test_non_numbers_and_out_of_range_stay_refused[1000000]",
    { validation::non_numbers_and_out_of_range_stay_refused_case_030() }
);
source_test!(
    omitted_and_null_still_mean_not_changing,
    "tests/test_flat_numeric_policy.py::test_omitted_and_null_still_mean_not_changing",
    { validation::omitted_and_null_still_mean_not_changing() }
);
source_test!(
    an_unprintable_integer_is_refused_not_crashed_case_032,
    "tests/test_flat_numeric_policy.py::test_an_unprintable_integer_is_refused_not_crashed[fields0]",
    { validation::an_unprintable_integer_is_refused_not_crashed_case_032() }
);
source_test!(
    an_unprintable_integer_is_refused_not_crashed_case_033,
    "tests/test_flat_numeric_policy.py::test_an_unprintable_integer_is_refused_not_crashed[fields1]",
    { validation::an_unprintable_integer_is_refused_not_crashed_case_033() }
);
source_test!(
    an_unprintable_integer_is_refused_not_crashed_case_034,
    "tests/test_flat_numeric_policy.py::test_an_unprintable_integer_is_refused_not_crashed[fields2]",
    { validation::an_unprintable_integer_is_refused_not_crashed_case_034() }
);
source_test!(
    a_secret_is_still_not_quoted_back,
    "tests/test_flat_numeric_policy.py::test_a_secret_is_still_not_quoted_back",
    { validation::a_secret_is_still_not_quoted_back() }
);
source_test!(
    the_server_conversion_refuses_a_number_it_would_change_case_036,
    "tests/test_flat_numeric_policy.py::test_the_server_conversion_refuses_a_number_it_would_change[cores-1.25]",
    { conversion_a::the_server_conversion_refuses_a_number_it_would_change_case_036() }
);
source_test!(
    the_server_conversion_refuses_a_number_it_would_change_case_037,
    "tests/test_flat_numeric_policy.py::test_the_server_conversion_refuses_a_number_it_would_change[cores-True]",
    { conversion_a::the_server_conversion_refuses_a_number_it_would_change_case_037() }
);
source_test!(
    the_server_conversion_refuses_a_number_it_would_change_case_038,
    "tests/test_flat_numeric_policy.py::test_the_server_conversion_refuses_a_number_it_would_change[cores-8]",
    { conversion_a::the_server_conversion_refuses_a_number_it_would_change_case_038() }
);
source_test!(
    the_server_conversion_refuses_a_number_it_would_change_case_039,
    "tests/test_flat_numeric_policy.py::test_the_server_conversion_refuses_a_number_it_would_change[cores-nan]",
    { conversion_a::the_server_conversion_refuses_a_number_it_would_change_case_039() }
);
source_test!(
    the_server_conversion_refuses_a_number_it_would_change_case_040,
    "tests/test_flat_numeric_policy.py::test_the_server_conversion_refuses_a_number_it_would_change[cores-inf]",
    { conversion_a::the_server_conversion_refuses_a_number_it_would_change_case_040() }
);
source_test!(
    the_server_conversion_refuses_a_number_it_would_change_case_041,
    "tests/test_flat_numeric_policy.py::test_the_server_conversion_refuses_a_number_it_would_change[cores--1]",
    { conversion_a::the_server_conversion_refuses_a_number_it_would_change_case_041() }
);
source_test!(
    the_server_conversion_refuses_a_number_it_would_change_case_042,
    "tests/test_flat_numeric_policy.py::test_the_server_conversion_refuses_a_number_it_would_change[memory-1.25]",
    { conversion_a::the_server_conversion_refuses_a_number_it_would_change_case_042() }
);
source_test!(
    the_server_conversion_refuses_a_number_it_would_change_case_043,
    "tests/test_flat_numeric_policy.py::test_the_server_conversion_refuses_a_number_it_would_change[memory-True]",
    { conversion_a::the_server_conversion_refuses_a_number_it_would_change_case_043() }
);
source_test!(
    the_server_conversion_refuses_a_number_it_would_change_case_044,
    "tests/test_flat_numeric_policy.py::test_the_server_conversion_refuses_a_number_it_would_change[memory-8]",
    { conversion_a::the_server_conversion_refuses_a_number_it_would_change_case_044() }
);
source_test!(
    the_server_conversion_refuses_a_number_it_would_change_case_045,
    "tests/test_flat_numeric_policy.py::test_the_server_conversion_refuses_a_number_it_would_change[memory-nan]",
    { conversion_a::the_server_conversion_refuses_a_number_it_would_change_case_045() }
);
source_test!(
    the_server_conversion_refuses_a_number_it_would_change_case_046,
    "tests/test_flat_numeric_policy.py::test_the_server_conversion_refuses_a_number_it_would_change[memory-inf]",
    { conversion_a::the_server_conversion_refuses_a_number_it_would_change_case_046() }
);
source_test!(
    the_server_conversion_refuses_a_number_it_would_change_case_047,
    "tests/test_flat_numeric_policy.py::test_the_server_conversion_refuses_a_number_it_would_change[memory--1]",
    { conversion_a::the_server_conversion_refuses_a_number_it_would_change_case_047() }
);
source_test!(
    the_server_conversion_refuses_a_number_it_would_change_case_048,
    "tests/test_flat_numeric_policy.py::test_the_server_conversion_refuses_a_number_it_would_change[mediaVideo-1.25]",
    { conversion_a::the_server_conversion_refuses_a_number_it_would_change_case_048() }
);
source_test!(
    the_server_conversion_refuses_a_number_it_would_change_case_049,
    "tests/test_flat_numeric_policy.py::test_the_server_conversion_refuses_a_number_it_would_change[mediaVideo-True]",
    { conversion_a::the_server_conversion_refuses_a_number_it_would_change_case_049() }
);
source_test!(
    the_server_conversion_refuses_a_number_it_would_change_case_050,
    "tests/test_flat_numeric_policy.py::test_the_server_conversion_refuses_a_number_it_would_change[mediaVideo-8]",
    { conversion_a::the_server_conversion_refuses_a_number_it_would_change_case_050() }
);
source_test!(
    the_server_conversion_refuses_a_number_it_would_change_case_051,
    "tests/test_flat_numeric_policy.py::test_the_server_conversion_refuses_a_number_it_would_change[mediaVideo-nan]",
    { conversion_a::the_server_conversion_refuses_a_number_it_would_change_case_051() }
);
source_test!(
    the_server_conversion_refuses_a_number_it_would_change_case_052,
    "tests/test_flat_numeric_policy.py::test_the_server_conversion_refuses_a_number_it_would_change[mediaVideo-inf]",
    { conversion_a::the_server_conversion_refuses_a_number_it_would_change_case_052() }
);
source_test!(
    the_server_conversion_refuses_a_number_it_would_change_case_053,
    "tests/test_flat_numeric_policy.py::test_the_server_conversion_refuses_a_number_it_would_change[mediaVideo--1]",
    { conversion_a::the_server_conversion_refuses_a_number_it_would_change_case_053() }
);
source_test!(
    the_server_conversion_refuses_a_number_it_would_change_case_054,
    "tests/test_flat_numeric_policy.py::test_the_server_conversion_refuses_a_number_it_would_change[mediaAudio-1.25]",
    { conversion_a::the_server_conversion_refuses_a_number_it_would_change_case_054() }
);
source_test!(
    the_server_conversion_refuses_a_number_it_would_change_case_055,
    "tests/test_flat_numeric_policy.py::test_the_server_conversion_refuses_a_number_it_would_change[mediaAudio-True]",
    { conversion_a::the_server_conversion_refuses_a_number_it_would_change_case_055() }
);
source_test!(
    the_server_conversion_refuses_a_number_it_would_change_case_056,
    "tests/test_flat_numeric_policy.py::test_the_server_conversion_refuses_a_number_it_would_change[mediaAudio-8]",
    { conversion_a::the_server_conversion_refuses_a_number_it_would_change_case_056() }
);
source_test!(
    the_server_conversion_refuses_a_number_it_would_change_case_057,
    "tests/test_flat_numeric_policy.py::test_the_server_conversion_refuses_a_number_it_would_change[mediaAudio-nan]",
    { conversion_a::the_server_conversion_refuses_a_number_it_would_change_case_057() }
);
source_test!(
    the_server_conversion_refuses_a_number_it_would_change_case_058,
    "tests/test_flat_numeric_policy.py::test_the_server_conversion_refuses_a_number_it_would_change[mediaAudio-inf]",
    { conversion_a::the_server_conversion_refuses_a_number_it_would_change_case_058() }
);
source_test!(
    the_server_conversion_refuses_a_number_it_would_change_case_059,
    "tests/test_flat_numeric_policy.py::test_the_server_conversion_refuses_a_number_it_would_change[mediaAudio--1]",
    { conversion_a::the_server_conversion_refuses_a_number_it_would_change_case_059() }
);
source_test!(
    the_server_conversion_refuses_a_number_it_would_change_case_060,
    "tests/test_flat_numeric_policy.py::test_the_server_conversion_refuses_a_number_it_would_change[mediaSpeakers-1.25]",
    { conversion_b::the_server_conversion_refuses_a_number_it_would_change_case_060() }
);
source_test!(
    the_server_conversion_refuses_a_number_it_would_change_case_061,
    "tests/test_flat_numeric_policy.py::test_the_server_conversion_refuses_a_number_it_would_change[mediaSpeakers-True]",
    { conversion_b::the_server_conversion_refuses_a_number_it_would_change_case_061() }
);
source_test!(
    the_server_conversion_refuses_a_number_it_would_change_case_062,
    "tests/test_flat_numeric_policy.py::test_the_server_conversion_refuses_a_number_it_would_change[mediaSpeakers-8]",
    { conversion_b::the_server_conversion_refuses_a_number_it_would_change_case_062() }
);
source_test!(
    the_server_conversion_refuses_a_number_it_would_change_case_063,
    "tests/test_flat_numeric_policy.py::test_the_server_conversion_refuses_a_number_it_would_change[mediaSpeakers-nan]",
    { conversion_b::the_server_conversion_refuses_a_number_it_would_change_case_063() }
);
source_test!(
    the_server_conversion_refuses_a_number_it_would_change_case_064,
    "tests/test_flat_numeric_policy.py::test_the_server_conversion_refuses_a_number_it_would_change[mediaSpeakers-inf]",
    { conversion_b::the_server_conversion_refuses_a_number_it_would_change_case_064() }
);
source_test!(
    the_server_conversion_refuses_a_number_it_would_change_case_065,
    "tests/test_flat_numeric_policy.py::test_the_server_conversion_refuses_a_number_it_would_change[mediaSpeakers--1]",
    { conversion_b::the_server_conversion_refuses_a_number_it_would_change_case_065() }
);
source_test!(
    the_server_conversion_refuses_a_number_it_would_change_case_066,
    "tests/test_flat_numeric_policy.py::test_the_server_conversion_refuses_a_number_it_would_change[maxTouchPoints-1.25]",
    { conversion_b::the_server_conversion_refuses_a_number_it_would_change_case_066() }
);
source_test!(
    the_server_conversion_refuses_a_number_it_would_change_case_067,
    "tests/test_flat_numeric_policy.py::test_the_server_conversion_refuses_a_number_it_would_change[maxTouchPoints-True]",
    { conversion_b::the_server_conversion_refuses_a_number_it_would_change_case_067() }
);
source_test!(
    the_server_conversion_refuses_a_number_it_would_change_case_068,
    "tests/test_flat_numeric_policy.py::test_the_server_conversion_refuses_a_number_it_would_change[maxTouchPoints-8]",
    { conversion_b::the_server_conversion_refuses_a_number_it_would_change_case_068() }
);
source_test!(
    the_server_conversion_refuses_a_number_it_would_change_case_069,
    "tests/test_flat_numeric_policy.py::test_the_server_conversion_refuses_a_number_it_would_change[maxTouchPoints-nan]",
    { conversion_b::the_server_conversion_refuses_a_number_it_would_change_case_069() }
);
source_test!(
    the_server_conversion_refuses_a_number_it_would_change_case_070,
    "tests/test_flat_numeric_policy.py::test_the_server_conversion_refuses_a_number_it_would_change[maxTouchPoints-inf]",
    { conversion_b::the_server_conversion_refuses_a_number_it_would_change_case_070() }
);
source_test!(
    the_server_conversion_refuses_a_number_it_would_change_case_071,
    "tests/test_flat_numeric_policy.py::test_the_server_conversion_refuses_a_number_it_would_change[maxTouchPoints--1]",
    { conversion_b::the_server_conversion_refuses_a_number_it_would_change_case_071() }
);
source_test!(
    the_server_conversion_refuses_a_number_it_would_change_case_072,
    "tests/test_flat_numeric_policy.py::test_the_server_conversion_refuses_a_number_it_would_change[devicePixelRatio-True]",
    { conversion_b::the_server_conversion_refuses_a_number_it_would_change_case_072() }
);
source_test!(
    the_server_conversion_refuses_a_number_it_would_change_case_073,
    "tests/test_flat_numeric_policy.py::test_the_server_conversion_refuses_a_number_it_would_change[devicePixelRatio-8]",
    { conversion_b::the_server_conversion_refuses_a_number_it_would_change_case_073() }
);
source_test!(
    the_server_conversion_refuses_a_number_it_would_change_case_074,
    "tests/test_flat_numeric_policy.py::test_the_server_conversion_refuses_a_number_it_would_change[devicePixelRatio-nan]",
    { conversion_b::the_server_conversion_refuses_a_number_it_would_change_case_074() }
);
source_test!(
    the_server_conversion_refuses_a_number_it_would_change_case_075,
    "tests/test_flat_numeric_policy.py::test_the_server_conversion_refuses_a_number_it_would_change[devicePixelRatio-inf]",
    { conversion_b::the_server_conversion_refuses_a_number_it_would_change_case_075() }
);
source_test!(
    the_server_conversion_refuses_a_number_it_would_change_case_076,
    "tests/test_flat_numeric_policy.py::test_the_server_conversion_refuses_a_number_it_would_change[devicePixelRatio--1]",
    { conversion_b::the_server_conversion_refuses_a_number_it_would_change_case_076() }
);
source_test!(
    the_server_conversion_refuses_a_number_it_would_change_case_077,
    "tests/test_flat_numeric_policy.py::test_the_server_conversion_refuses_a_number_it_would_change[seed-1.25]",
    { conversion_b::the_server_conversion_refuses_a_number_it_would_change_case_077() }
);
source_test!(
    the_server_conversion_refuses_a_number_it_would_change_case_078,
    "tests/test_flat_numeric_policy.py::test_the_server_conversion_refuses_a_number_it_would_change[seed-True]",
    { conversion_b::the_server_conversion_refuses_a_number_it_would_change_case_078() }
);
source_test!(
    the_server_conversion_refuses_a_number_it_would_change_case_079,
    "tests/test_flat_numeric_policy.py::test_the_server_conversion_refuses_a_number_it_would_change[seed-8]",
    { conversion_b::the_server_conversion_refuses_a_number_it_would_change_case_079() }
);
source_test!(
    the_server_conversion_refuses_a_number_it_would_change_case_080,
    "tests/test_flat_numeric_policy.py::test_the_server_conversion_refuses_a_number_it_would_change[seed-nan]",
    { conversion_b::the_server_conversion_refuses_a_number_it_would_change_case_080() }
);
source_test!(
    the_server_conversion_refuses_a_number_it_would_change_case_081,
    "tests/test_flat_numeric_policy.py::test_the_server_conversion_refuses_a_number_it_would_change[seed-inf]",
    { conversion_b::the_server_conversion_refuses_a_number_it_would_change_case_081() }
);
source_test!(
    the_server_conversion_refuses_a_number_it_would_change_case_082,
    "tests/test_flat_numeric_policy.py::test_the_server_conversion_refuses_a_number_it_would_change[seed--1]",
    { conversion_b::the_server_conversion_refuses_a_number_it_would_change_case_082() }
);
source_test!(
    the_core_conversion_stays_tolerant_for_legacy_readers,
    "tests/test_flat_numeric_policy.py::test_the_core_conversion_stays_tolerant_for_legacy_readers",
    { conversion_b::the_core_conversion_stays_tolerant_for_legacy_readers() }
);
