// Dashboard and habits management logic
import api from './api.js';
import { UIManager, DOMUtils } from './ui.js';
import { getUsername } from './auth.js';

const ui = new UIManager();

export async function setupDashboard(userId) {
    ui.renderTemplate('dashboard-page');

    // Set user greeting
    const username = getUsername();
    const greeting = document.getElementById('user-greeting');
    if (greeting) {
        greeting.textContent = `Hello, ${username}!`;
    }

    // Load and display statistics
    await loadStatistics(userId);

    // Load and display habits
    await loadHabits(userId);

    // Setup event listeners
    setupDashboardEvents(userId);
}

async function loadStatistics(userId) {
    try {
        const stats = await api.getStatistics(userId);

        document.getElementById('stat-active').textContent = stats.total_habits || 0;
        document.getElementById('stat-completed').textContent = stats.completed_today || 0;
        document.getElementById('stat-rate').textContent = `${Math.round((stats.completion_rate || 0) * 100)}%`;
    } catch (error) {
        console.error('Failed to load statistics:', error);
        ui.showToast('Failed to load statistics', 'error');
    }
}

async function loadHabits(userId) {
    try {
        const habits = await api.getHabits(userId);
        const habitsList = document.getElementById('habits-list');

        if (!habits || habits.length === 0) {
            habitsList.innerHTML = '<p style="text-align: center; color: #999; padding: 40px;">No habits yet. Create one to get started!</p>';
            return;
        }

        habitsList.innerHTML = '';

        for (const habit of habits) {
            const habitCard = createHabitCard(habit, userId);
            habitsList.appendChild(habitCard);
        }
    } catch (error) {
        console.error('Failed to load habits:', error);
        ui.showToast('Failed to load habits', 'error');
    }
}

function createHabitCard(habit, userId) {
    const template = document.getElementById('habit-card');
    const card = template.content.cloneNode(true);

    card.querySelector('.habit-name').textContent = habit.name;
    card.querySelector('.habit-description').textContent = habit.description || 'No description';

    const frequencyBadge = card.querySelector('.frequency-badge');
    frequencyBadge.textContent = habit.frequency.charAt(0).toUpperCase() + habit.frequency.slice(1);

    const streakBadge = card.querySelector('.streak-badge');
    streakBadge.textContent = `🔥 ${habit.current_streak || 0} day streak`;

    // Completed button
    card.querySelector('.log-completed-btn').addEventListener('click', () => {
        logHabitStatus(userId, habit.id, 'completed');
    });

    // Skipped button
    card.querySelector('.log-skipped-btn').addEventListener('click', () => {
        logHabitStatus(userId, habit.id, 'skipped');
    });

    // View logs button
    card.querySelector('.view-logs-btn').addEventListener('click', () => {
        showHabitLogs(userId, habit.id, habit.name);
    });

    // Edit button
    card.querySelector('.edit-habit-btn').addEventListener('click', () => {
        showHabitModal(userId, habit);
    });

    // Delete button
    card.querySelector('.delete-habit-btn').addEventListener('click', () => {
        deleteHabit(userId, habit.id, habit.name);
    });

    return card;
}

async function logHabitStatus(userId, habitId, status) {
    const today = new Date().toISOString().split('T')[0];

    try {
        await api.logHabit(userId, habitId, {
            log_date: today,
            status: status,
        });

        ui.showToast(`Habit marked as ${status}!`, 'success');
        await loadHabits(userId);
        await loadStatistics(userId);
    } catch (error) {
        console.error('Failed to log habit:', error);
        ui.showToast(error.message || 'Failed to log habit', 'error');
    }
}

async function showHabitLogs(userId, habitId, habitName) {
    try {
        // Ensure logs modal exists in DOM
        let modal = document.getElementById('logs-modal');
        if (!modal) {
            const template = document.getElementById('logs-modal-template');
            if (template && template.tagName === 'TEMPLATE') {
                const clone = template.content.cloneNode(true);
                document.body.appendChild(clone);
                modal = document.getElementById('logs-modal');
            }
        }

        if (!modal) {
            console.error('Logs modal not found');
            return;
        }

        const logs = await api.getHabitLogs(userId, habitId);

        ui.showModal('logs-modal');
        const logsList = document.getElementById('logs-list');
        if (!logsList) {
            console.error('Logs list element not found');
            return;
        }

        logsList.innerHTML = '';

        if (!logs || logs.length === 0) {
            logsList.innerHTML = '<p style="text-align: center; color: #999; padding: 20px;">No logs yet</p>';
            return;
        }

        logs.forEach(log => {
            const logEntry = document.createElement('div');
            logEntry.className = 'log-entry';
            logEntry.innerHTML = `
                <span class="log-date">${DOMUtils.formatDate(log.log_date)}</span>
                <span class="log-status ${log.status}">${log.status}</span>
            `;
            logsList.appendChild(logEntry);
        });

        // Setup close button
        const closeBtn = document.querySelector('#logs-modal .modal-close');
        if (closeBtn) {
            closeBtn.addEventListener('click', () => {
                ui.hideModal('logs-modal');
            });
        }
    } catch (error) {
        console.error('Failed to load logs:', error);
        ui.showToast('Failed to load logs', 'error');
    }
}

function showHabitModal(userId, habitToEdit = null) {
    // Ensure modal exists in DOM
    let modal = document.getElementById('habit-modal');
    if (!modal) {
        const template = document.getElementById('habit-modal-template');
        if (template && template.tagName === 'TEMPLATE') {
            const clone = template.content.cloneNode(true);
            document.body.appendChild(clone);
            modal = document.getElementById('habit-modal');
        }
    }

    if (!modal) {
        console.error('Habit modal not found');
        return;
    }

    ui.showModal('habit-modal');

    // Query for form elements
    const form = document.getElementById('habit-form');
    const title = document.getElementById('modal-title');
    const nameField = document.getElementById('habit-name');
    const descriptionField = document.getElementById('habit-description');
    const frequencyField = document.getElementById('habit-frequency');
    const categoryField = document.getElementById('habit-category');

    if (!form || !title || !nameField) {
        console.error('Modal form elements not found', { form, title, nameField });
        return;
    }

    if (habitToEdit) {
        title.textContent = 'Edit Habit';
        nameField.value = habitToEdit.name;
        descriptionField.value = habitToEdit.description || '';
        frequencyField.value = habitToEdit.frequency;
        categoryField.value = habitToEdit.category || '';
    } else {
        title.textContent = 'New Habit';
        DOMUtils.clearForm(form);
    }

    // Remove old submit handler by cloning
    const newForm = form.cloneNode(true);
    form.parentElement.replaceChild(newForm, form);

    newForm.addEventListener('submit', async (e) => {
        e.preventDefault();

        const data = {
            name: newForm.elements['habit-name'].value,
            description: newForm.elements['habit-description'].value,
            frequency: newForm.elements['habit-frequency'].value,
            category: newForm.elements['habit-category'].value,
        };

        try {
            if (habitToEdit) {
                await api.updateHabit(userId, habitToEdit.id, data);
                ui.showToast('Habit updated!', 'success');
            } else {
                await api.createHabit(userId, data);
                ui.showToast('Habit created!', 'success');
            }

            ui.hideModal('habit-modal');
            await loadHabits(userId);
        } catch (error) {
            console.error('Failed to save habit:', error);
            ui.showToast(error.message || 'Failed to save habit', 'error');
        }
    });

    // Setup close/cancel buttons
    const closeBtn = document.querySelector('#habit-modal .modal-close');
    const cancelBtn = document.querySelector('#habit-modal .modal-cancel');

    if (closeBtn) {
        closeBtn.addEventListener('click', () => {
            ui.hideModal('habit-modal');
        });
    }

    if (cancelBtn) {
        cancelBtn.addEventListener('click', (e) => {
            e.preventDefault();
            ui.hideModal('habit-modal');
        });
    }
}

async function deleteHabit(userId, habitId, habitName) {
    if (!confirm(`Are you sure you want to delete "${habitName}"?`)) {
        return;
    }

    try {
        await api.deleteHabit(userId, habitId);
        ui.showToast('Habit deleted', 'success');
        await loadHabits(userId);
        await loadStatistics(userId);
    } catch (error) {
        console.error('Failed to delete habit:', error);
        ui.showToast(error.message || 'Failed to delete habit', 'error');
    }
}

function setupDashboardEvents(userId) {
    // Add habit button
    const addBtn = document.getElementById('add-habit-btn');
    if (addBtn) {
        addBtn.addEventListener('click', () => {
            showHabitModal(userId);
        });
    }

    // Logout button
    const logoutBtn = document.getElementById('logout-btn');
    if (logoutBtn) {
        logoutBtn.addEventListener('click', () => {
            const { logout } = require('./auth.js');
            logout();
            window.location.href = '/';
        });
    }
}
