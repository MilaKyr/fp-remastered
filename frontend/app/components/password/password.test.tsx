import '@testing-library/jest-dom'
import { renderLight, renderDark, screen, act, } from '../../../test-utils';
import { PasswordStrength } from "./PasswordStrength";
import { ZXCVBNResult } from "zxcvbn";
import { PasswordPwnd } from "./PasswordPwnd";

describe('PasswordStrength component', () => {
    
    it('renders logo', () => {
        const fakeResult: ZXCVBNResult = {
            guesses: 1,
            guesses_log10: 0,
            crack_times_seconds: {
                online_throttling_100_per_hour: 1,
                online_no_throttling_10_per_second: 1,
                offline_slow_hashing_1e4_per_second: 1,
                offline_fast_hashing_1e10_per_second: 1,
            },
            crack_times_display: {
                online_throttling_100_per_hour: 1,
                online_no_throttling_10_per_second: 1,
                offline_slow_hashing_1e4_per_second: 1,
                offline_fast_hashing_1e10_per_second: 1,
            },
            score: 0,
            feedback: {
                warning: "Straight rows of keys are easy to guess",
                suggestions: ["test"]
            },
            sequence: [],
            calc_time: 10,
        }
        renderLight(<PasswordStrength passwordStrength={fakeResult} />);

        const button = screen.getByLabelText('Password strength 0');

        expect(button).toBeVisible()
    })


    it('renders proper text', () => {
        const fakeResult: ZXCVBNResult = {
            guesses: 1,
            guesses_log10: 0,
            crack_times_seconds: {
                online_throttling_100_per_hour: 1,
                online_no_throttling_10_per_second: 1,
                offline_slow_hashing_1e4_per_second: 1,
                offline_fast_hashing_1e10_per_second: 1,
            },
            crack_times_display: {
                online_throttling_100_per_hour: 1,
                online_no_throttling_10_per_second: 1,
                offline_slow_hashing_1e4_per_second: 1,
                offline_fast_hashing_1e10_per_second: 1,
            },
            score: 0,
            feedback: {
                warning: "Straight rows of keys are easy to guess",
                suggestions: ["test"]
            },
            sequence: [],
            calc_time: 10,
        }
        renderLight(<PasswordStrength passwordStrength={fakeResult} />);

        const button = screen.getByText('It will take 1 to crack the password');

        expect(button).toBeVisible()
    })


    it('renders proper text2', () => {
        const fakeResult: ZXCVBNResult = {
            guesses: 1,
            guesses_log10: 0,
            crack_times_seconds: {
                online_throttling_100_per_hour: 1,
                online_no_throttling_10_per_second: 1,
                offline_slow_hashing_1e4_per_second: 1,
                offline_fast_hashing_1e10_per_second: 1,
            },
            crack_times_display: {
                online_throttling_100_per_hour: "10 hours",
                online_no_throttling_10_per_second: 1,
                offline_slow_hashing_1e4_per_second: 1,
                offline_fast_hashing_1e10_per_second: 1,
            },
            score: 0,
            feedback: {
                warning: "Straight rows of keys are easy to guess",
                suggestions: ["test"]
            },
            sequence: [],
            calc_time: 10,
        }
        renderLight(<PasswordStrength passwordStrength={fakeResult} />);

        const button = screen.getByText('It will take 10 hours to crack the password');

        expect(button).toBeVisible()
    })

    it('does renders score 0', () => {

        const fakeResult: ZXCVBNResult = {
            guesses: 1,
            guesses_log10: 0,
            crack_times_seconds: {
                online_throttling_100_per_hour: 1,
                online_no_throttling_10_per_second: 1,
                offline_slow_hashing_1e4_per_second: 1,
                offline_fast_hashing_1e10_per_second: 1,
            },
            crack_times_display: {
                online_throttling_100_per_hour: "10 hours",
                online_no_throttling_10_per_second: 1,
                offline_slow_hashing_1e4_per_second: 1,
                offline_fast_hashing_1e10_per_second: 1,
            },
            score: 0,
            feedback: {
                warning: "Straight rows of keys are easy to guess",
                suggestions: ["test"]
            },
            sequence: [],
            calc_time: 10,
        }

        renderLight(<PasswordStrength passwordStrength={fakeResult} />);

        const button = screen.getByLabelText('Password strength 0');

        expect(button.ariaValueNow).toBe("100")

        const button1 = screen.getByLabelText('Password strength 1');

        expect(button1.ariaValueNow).toBe("0")

    })

    it('does renders score 1', () => {

        const fakeResult: ZXCVBNResult = {
            guesses: 1,
            guesses_log10: 0,
            crack_times_seconds: {
                online_throttling_100_per_hour: 1,
                online_no_throttling_10_per_second: 1,
                offline_slow_hashing_1e4_per_second: 1,
                offline_fast_hashing_1e10_per_second: 1,
            },
            crack_times_display: {
                online_throttling_100_per_hour: "10 hours",
                online_no_throttling_10_per_second: 1,
                offline_slow_hashing_1e4_per_second: 1,
                offline_fast_hashing_1e10_per_second: 1,
            },
            score: 1,
            feedback: {
                warning: "Straight rows of keys are easy to guess",
                suggestions: ["test"]
            },
            sequence: [],
            calc_time: 10,
        }

        renderLight(<PasswordStrength passwordStrength={fakeResult} />);

        const button = screen.getByLabelText('Password strength 0');

        expect(button.ariaValueNow).toBe("100")

        const button1 = screen.getByLabelText('Password strength 1');

        expect(button1.ariaValueNow).toBe("100")

        const button2 = screen.getByLabelText('Password strength 2');

        expect(button2.ariaValueNow).toBe("0")

    })

    it('does renders score 2', () => {

        const fakeResult: ZXCVBNResult = {
            guesses: 1,
            guesses_log10: 0,
            crack_times_seconds: {
                online_throttling_100_per_hour: 1,
                online_no_throttling_10_per_second: 1,
                offline_slow_hashing_1e4_per_second: 1,
                offline_fast_hashing_1e10_per_second: 1,
            },
            crack_times_display: {
                online_throttling_100_per_hour: "10 hours",
                online_no_throttling_10_per_second: 1,
                offline_slow_hashing_1e4_per_second: 1,
                offline_fast_hashing_1e10_per_second: 1,
            },
            score: 2,
            feedback: {
                warning: "Straight rows of keys are easy to guess",
                suggestions: ["test"]
            },
            sequence: [],
            calc_time: 10,
        }

        renderLight(<PasswordStrength passwordStrength={fakeResult} />);

        const button = screen.getByLabelText('Password strength 0');

        expect(button.ariaValueNow).toBe("100")

        const button1 = screen.getByLabelText('Password strength 1');

        expect(button1.ariaValueNow).toBe("100")

        const button2 = screen.getByLabelText('Password strength 2');

        expect(button2.ariaValueNow).toBe("100")

        const button3 = screen.getByLabelText('Password strength 3');

        expect(button3.ariaValueNow).toBe("0")

    })


    it('does renders score 3', () => {

        const fakeResult: ZXCVBNResult = {
            guesses: 1,
            guesses_log10: 0,
            crack_times_seconds: {
                online_throttling_100_per_hour: 1,
                online_no_throttling_10_per_second: 1,
                offline_slow_hashing_1e4_per_second: 1,
                offline_fast_hashing_1e10_per_second: 1,
            },
            crack_times_display: {
                online_throttling_100_per_hour: "10 hours",
                online_no_throttling_10_per_second: 1,
                offline_slow_hashing_1e4_per_second: 1,
                offline_fast_hashing_1e10_per_second: 1,
            },
            score: 3,
            feedback: {
                warning: "Straight rows of keys are easy to guess",
                suggestions: ["test"]
            },
            sequence: [],
            calc_time: 10,
        }

        renderLight(<PasswordStrength passwordStrength={fakeResult} />);

        const button = screen.getByLabelText('Password strength 0');

        expect(button.ariaValueNow).toBe("100")

        const button1 = screen.getByLabelText('Password strength 1');

        expect(button1.ariaValueNow).toBe("100")

        const button2 = screen.getByLabelText('Password strength 2');

        expect(button2.ariaValueNow).toBe("100")

        const button3 = screen.getByLabelText('Password strength 3');

        expect(button3.ariaValueNow).toBe("100")

        const button4 = screen.getByLabelText('Password strength 4');

        expect(button4.ariaValueNow).toBe("0")

    })

    it('does renders score 4', () => {

        const fakeResult: ZXCVBNResult = {
            guesses: 1,
            guesses_log10: 0,
            crack_times_seconds: {
                online_throttling_100_per_hour: 1,
                online_no_throttling_10_per_second: 1,
                offline_slow_hashing_1e4_per_second: 1,
                offline_fast_hashing_1e10_per_second: 1,
            },
            crack_times_display: {
                online_throttling_100_per_hour: "10 hours",
                online_no_throttling_10_per_second: 1,
                offline_slow_hashing_1e4_per_second: 1,
                offline_fast_hashing_1e10_per_second: 1,
            },
            score: 4,
            feedback: {
                warning: "Straight rows of keys are easy to guess",
                suggestions: ["test"]
            },
            sequence: [],
            calc_time: 10,
        }

        renderLight(<PasswordStrength passwordStrength={fakeResult} />);

        const button = screen.getByLabelText('Password strength 0');

        expect(button.ariaValueNow).toBe("100")

        const button1 = screen.getByLabelText('Password strength 1');

        expect(button1.ariaValueNow).toBe("100")

        const button2 = screen.getByLabelText('Password strength 2');

        expect(button2.ariaValueNow).toBe("100")

        const button3 = screen.getByLabelText('Password strength 3');

        expect(button3.ariaValueNow).toBe("100")

        const button4 = screen.getByLabelText('Password strength 4');

        expect(button4.ariaValueNow).toBe("100")

    })
})



describe('PasswordPwnd component', () => {
    it('renders', () => {
        renderLight(<PasswordPwnd password={"password"} />);

        const button = screen.getByText('Check password in known breaches');

        expect(button).toBeVisible()
    })

})