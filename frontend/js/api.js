// API client for communicating with the Rust backend
// For vanilla JS, we read from window config or use default
// This allows configuration via:
// 1. window.API_BASE_URL global variable (set in HTML)
// 2. Environment variable in .env file (loaded by script)
// 3. Default fallback
const API_BASE_URL = window.API_BASE_URL || 'http://localhost:3000/api';

class ApiClient {
    constructor(baseUrl) {
        this.baseUrl = baseUrl;
    }

    async request(method, endpoint, data = null) {
        const url = `${this.baseUrl}${endpoint}`;
        const options = {
            method,
            headers: {
                'Content-Type': 'application/json',
            },
        };

        // Add authorization token if available
        const token = localStorage.getItem('auth_token');
        if (token) {
            options.headers['Authorization'] = `Bearer ${token}`;
        }

        if (data) {
            options.body = JSON.stringify(data);
        }

        try {
            const response = await fetch(url, options);
            
            // Check if response is JSON
            const contentType = response.headers.get('content-type');
            let result;
            
            if (contentType && contentType.includes('application/json')) {
                result = await response.json();
            } else {
                result = await response.text();
            }

            if (!response.ok) {
                throw {
                    status: response.status,
                    data: result,
                    message: result.message || result || 'Request failed',
                };
            }

            return result;
        } catch (error) {
            if (error.status === 401) {
                // Token expired or invalid
                localStorage.removeItem('auth_token');
                localStorage.removeItem('user_id');
                window.location.href = '/';
            }
            throw error;
        }
    }

    // Auth endpoints
    register(username, email, password) {
        return this.request('POST', '/auth/register', { username, email, password });
    }

    login(email, password) {
        return this.request('POST', '/auth/login', { email, password });
    }

    getProfile(userId) {
        return this.request('GET', `/auth/profile/${userId}`);
    }

    // Habit endpoints
    createHabit(userId, habitData) {
        return this.request('POST', `/users/${userId}/habits`, habitData);
    }

    getHabits(userId) {
        return this.request('GET', `/users/${userId}/habits`);
    }

    getHabit(userId, habitId) {
        return this.request('GET', `/users/${userId}/habits/${habitId}`);
    }

    updateHabit(userId, habitId, habitData) {
        return this.request('PUT', `/users/${userId}/habits/${habitId}`, habitData);
    }

    deleteHabit(userId, habitId) {
        return this.request('DELETE', `/users/${userId}/habits/${habitId}`);
    }

    archiveHabit(userId, habitId) {
        return this.request('POST', `/users/${userId}/habits/${habitId}/archive`);
    }

    // Logging endpoints
    logHabit(userId, habitId, logData) {
        return this.request('POST', `/users/${userId}/habits/${habitId}/logs`, logData);
    }

    getHabitLogs(userId, habitId) {
        return this.request('GET', `/users/${userId}/habits/${habitId}/logs`);
    }

    updateLog(userId, habitId, logId, logData) {
        return this.request('PUT', `/users/${userId}/habits/${habitId}/logs/${logId}`, logData);
    }

    // Streak endpoints
    getStreak(userId, habitId) {
        return this.request('GET', `/users/${userId}/habits/${habitId}/streak`);
    }

    // Goal endpoints
    createGoal(userId, habitId, goalData) {
        return this.request('POST', `/users/${userId}/habits/${habitId}/goals`, goalData);
    }

    getGoals(userId, habitId) {
        return this.request('GET', `/users/${userId}/habits/${habitId}/goals`);
    }

    getActiveGoals(userId) {
        return this.request('GET', `/users/${userId}/goals`);
    }

    // Statistics endpoints
    getStatistics(userId) {
        return this.request('GET', `/users/${userId}/statistics`);
    }

    getHabitStatistics(userId, habitId) {
        return this.request('GET', `/users/${userId}/habits/${habitId}/statistics`);
    }
}

export default new ApiClient(API_BASE_URL);
