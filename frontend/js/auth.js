// Authentication page logic
import api from './api.js';
import { UIManager, DOMUtils } from './ui.js';

const ui = new UIManager();

export function setupAuthPages(onAuthSuccess) {
    let isLoginMode = true;

    function toggleAuthMode() {
        isLoginMode = !isLoginMode;
        if (isLoginMode) {
            ui.renderTemplate('login-page');
            setupLoginForm(onAuthSuccess);
            setupAuthToggle(toggleAuthMode);
        } else {
            ui.renderTemplate('register-page');
            setupRegisterForm(onAuthSuccess);
            setupAuthToggle(toggleAuthMode);
        }
    }

    function setupLoginForm(callback) {
        const form = document.getElementById('login-form');
        const errorDiv = document.getElementById('login-error');

        form.addEventListener('submit', async (e) => {
            e.preventDefault();
            errorDiv.style.display = 'none';

            const email = document.getElementById('login-email').value;
            const password = document.getElementById('login-password').value;

            try {
                const response = await api.login(email, password);
                
                // Store token and user ID
                localStorage.setItem('auth_token', response.token);
                localStorage.setItem('user_id', response.user.id);
                localStorage.setItem('username', response.user.username);

                ui.showToast(`Welcome back, ${response.user.username}!`, 'success');
                callback(response.user.id);
            } catch (error) {
                errorDiv.textContent = error.message || 'Login failed. Please try again.';
                errorDiv.style.display = 'block';
                console.error('Login error:', error);
            }
        });
    }

    function setupRegisterForm(callback) {
        const form = document.getElementById('register-form');
        const errorDiv = document.getElementById('register-error');

        form.addEventListener('submit', async (e) => {
            e.preventDefault();
            errorDiv.style.display = 'none';

            const username = document.getElementById('register-username').value;
            const email = document.getElementById('register-email').value;
            const password = document.getElementById('register-password').value;

            if (password.length < 6) {
                errorDiv.textContent = 'Password must be at least 6 characters.';
                errorDiv.style.display = 'block';
                return;
            }

            try {
                const response = await api.register(username, email, password);
                
                // Store token and user ID
                localStorage.setItem('auth_token', response.token);
                localStorage.setItem('user_id', response.user.id);
                localStorage.setItem('username', response.user.username);

                ui.showToast(`Welcome, ${response.user.username}! Account created.`, 'success');
                callback(response.user.id);
            } catch (error) {
                errorDiv.textContent = error.message || 'Registration failed. Please try again.';
                errorDiv.style.display = 'block';
                console.error('Registration error:', error);
            }
        });
    }

    function setupAuthToggle(toggle) {
        const toggleLink = document.querySelector('[id$="toggle-login"], [id$="toggle-register"]');
        if (toggleLink) {
            toggleLink.addEventListener('click', (e) => {
                e.preventDefault();
                toggle();
            });
        }
    }

    // Initial setup
    if (isLoginMode) {
        ui.renderTemplate('login-page');
        setupLoginForm(onAuthSuccess);
        setupAuthToggle(toggleAuthMode);
    }
}

export function logout() {
    localStorage.removeItem('auth_token');
    localStorage.removeItem('user_id');
    localStorage.removeItem('username');
    ui.showToast('Logged out successfully', 'info');
}

export function isLoggedIn() {
    return !!localStorage.getItem('auth_token') && !!localStorage.getItem('user_id');
}

export function getUserId() {
    return localStorage.getItem('user_id');
}

export function getUsername() {
    return localStorage.getItem('username');
}
